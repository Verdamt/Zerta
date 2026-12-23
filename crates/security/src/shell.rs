use crate::error::SecurityError;
use std::path::{Path, PathBuf};

/// Target shell syntax dialect for safe argument quoting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShellDialect {
    /// POSIX-compliant shells (`sh`, `bash`, `zsh`, `dash`, `ash`, `ksh`, `mksh`) where `\` is
    /// literal inside single quotes.
    #[default]
    Posix,
    /// Fish shell (`fish`), which interprets `\\` and `\'` escapes inside single quotes.
    Fish,
    /// Unrecognized or non-POSIX shell (e.g. `nu`/`nushell`, `tcsh`, `csh`, `pwsh`) or non-shell
    /// foreground process (`vim`, `ssh`, `sudo`). Quoting fails closed rather than guessing POSIX.
    Unsupported,
}

impl ShellDialect {
    /// Infers the quoting dialect from a shell binary path or process name (`/proc/<pid>/comm`).
    ///
    /// Uses an explicit allowlist of known POSIX shells and `fish`; unrecognized shells or
    /// interactive applications return [`ShellDialect::Unsupported`] so callers fail closed.
    #[must_use]
    pub fn from_shell_path(shell: &Path) -> Self {
        let Some(name) = shell.file_name().and_then(|n| n.to_str()) else {
            return Self::Unsupported;
        };
        let stripped = name.trim_start_matches('-');
        let normalized = stripped
            .strip_suffix(".exe")
            .unwrap_or(stripped)
            .to_ascii_lowercase();
        match normalized.as_str() {
            "sh" | "bash" | "zsh" | "dash" | "ash" | "ksh" | "mksh" | "pdksh" | "oksh" => {
                Self::Posix
            }
            "fish" => Self::Fish,
            _ => Self::Unsupported,
        }
    }

    /// Infers the quoting dialect from a shell path or process name string.
    #[must_use]
    pub fn from_shell_str(shell: &str) -> Self {
        Self::from_shell_path(Path::new(shell))
    }

    /// Returns `true` if this dialect represents a supported interactive shell safe for quoting.
    #[must_use]
    pub const fn is_supported(self) -> bool {
        !matches!(self, Self::Unsupported)
    }
}

fn reject_control_chars(input: &str) -> Result<(), SecurityError> {
    for byte in input.bytes() {
        if byte < 0x20 || byte == 0x7f {
            return Err(SecurityError::DisallowedControlChar { byte });
        }
    }
    Ok(())
}

/// Quotes an arbitrary string for safe insertion into a POSIX shell (`sh`, `bash`, `zsh`, `dash`, `ksh`).
///
/// Do **not** use this for `fish` (which interprets `\` escapes inside single quotes); use
/// [`shell_quote_fish`] or [`shell_quote`] with [`ShellDialect::Fish`] instead.
///
/// Rejects ASCII control characters (`0x00..=0x1F` and `0x7F`, including `\r`, `\n`, `\0`, and ESC)
/// so crafted filenames can never inject a second command or terminal escape sequence.
/// All other characters are wrapped in single quotes with internal `'` escaped as `'\''`.
pub fn shell_quote_posix(input: &str) -> Result<String, SecurityError> {
    reject_control_chars(input)?;

    let mut out = String::with_capacity(input.len() + 2);
    out.push('\'');
    for ch in input.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    Ok(out)
}

/// Quotes an arbitrary string for safe insertion into the `fish` shell.
///
/// Because `fish` treats `\` as an escape prefix inside single quotes (`\\` and `\'`),
/// every `\` is doubled to `\\` and every `'` is escaped as `\'` inside `'...'`.
/// Rejects ASCII control characters (`0x00..=0x1F` and `0x7F`).
pub fn shell_quote_fish(input: &str) -> Result<String, SecurityError> {
    reject_control_chars(input)?;

    let mut out = String::with_capacity(input.len() + 2);
    out.push('\'');
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            _ => out.push(ch),
        }
    }
    out.push('\'');
    Ok(out)
}

/// Quotes `input` safely for the specified [`ShellDialect`].
///
/// Fails closed with [`SecurityError::InvalidShellBinary`] when `dialect` is
/// [`ShellDialect::Unsupported`].
pub fn shell_quote(input: &str, dialect: ShellDialect) -> Result<String, SecurityError> {
    match dialect {
        ShellDialect::Posix => shell_quote_posix(input),
        ShellDialect::Fish => shell_quote_fish(input),
        ShellDialect::Unsupported => Err(SecurityError::InvalidShellBinary {
            path: PathBuf::from("<unsupported-shell>"),
            reason: "refusing to quote for unsupported shell or non-shell foreground process",
        }),
    }
}

/// Safely quotes a filesystem path for insertion into a POSIX terminal (`Shift+Click` / FuzzyFinder).
pub fn quote_path_for_terminal(path: &Path) -> Result<String, SecurityError> {
    quote_path_for_shell(path, ShellDialect::Posix)
}

/// Safely quotes a filesystem path for insertion into a terminal running `dialect`.
pub fn quote_path_for_shell(path: &Path, dialect: ShellDialect) -> Result<String, SecurityError> {
    let raw = path
        .to_str()
        .ok_or_else(|| SecurityError::NonUtf8Path(path.to_path_buf()))?;
    shell_quote(raw, dialect)
}

/// Builds a command-injection-safe `cd` command for POSIX shells (includes trailing `\r`).
///
/// Uses `--` so directory names beginning with `-` cannot be interpreted as `cd` flags.
pub fn build_cd_command(dir: &Path) -> Result<String, SecurityError> {
    build_cd_command_for_shell(dir, ShellDialect::Posix)
}

/// Builds a command-injection-safe `cd` command for `dialect` (includes trailing `\r`).
///
/// Uses `--` so directory names beginning with `-` cannot be interpreted as `cd` flags.
pub fn build_cd_command_for_shell(
    dir: &Path,
    dialect: ShellDialect,
) -> Result<String, SecurityError> {
    let quoted = quote_path_for_shell(dir, dialect)?;
    Ok(format!("cd -- {quoted}\r"))
}

/// Validates that `shell` resolves to an existing regular executable file.
pub fn validate_shell_binary(shell: &Path) -> Result<PathBuf, SecurityError> {
    if shell.as_os_str().is_empty() {
        return Err(SecurityError::InvalidShellBinary {
            path: shell.to_path_buf(),
            reason: "shell path is empty",
        });
    }

    let canonical = std::fs::canonicalize(shell).map_err(|source| SecurityError::Io {
        path: shell.to_path_buf(),
        source,
    })?;
    let meta = std::fs::metadata(&canonical).map_err(|source| SecurityError::Io {
        path: canonical.clone(),
        source,
    })?;

    if !meta.file_type().is_file() {
        return Err(SecurityError::InvalidShellBinary {
            path: canonical,
            reason: "target is not a regular file",
        });
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return Err(SecurityError::InvalidShellBinary {
                path: canonical,
                reason: "file does not have execute permission",
            });
        }
    }

    Ok(canonical)
}

/// Heuristic check indicating whether opening a file externally warrants an execution warning.
#[must_use]
pub fn is_potentially_executable(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let lower = ext.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "sh" | "bash" | "zsh" | "desktop" | "appimage" | "run" | "bin" | "exe" | "bat" | "cmd"
        ) {
            return true;
        }
    }

    #[cfg(unix)]
    if let Ok(meta) = std::fs::metadata(path) {
        use std::os::unix::fs::PermissionsExt;
        if meta.file_type().is_file() && (meta.permissions().mode() & 0o111 != 0) {
            return true;
        }
    }

    false
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn quotes_hostile_filenames_without_shell_evaluation() {
        let payloads = [
            "normal_dir",
            "dir with spaces",
            "foo\"; id; #",
            "$(touch /tmp/zerta_should_never_exist)",
            "`whoami`",
            "it's a 'quoted' $HOME dir",
            "-rf",
            "--help",
            "unicode_日本語_🚀",
        ];

        for payload in payloads {
            let quoted = shell_quote_posix(payload).unwrap();
            let output = Command::new("/bin/sh")
                .arg("-c")
                .arg(format!("printf '%s' {quoted}"))
                .output()
                .expect("spawn /bin/sh");
            assert!(output.status.success());
            let round_tripped = String::from_utf8(output.stdout).unwrap();
            assert_eq!(round_tripped, payload, "mismatch for payload {payload:?}");
        }
    }

    #[test]
    fn rejects_control_characters_in_shell_quoting() {
        assert!(matches!(
            shell_quote_posix("bad\nwhoami"),
            Err(SecurityError::DisallowedControlChar { byte: b'\n' })
        ));
        assert!(matches!(
            shell_quote_posix("bad\rcmd"),
            Err(SecurityError::DisallowedControlChar { byte: b'\r' })
        ));
        assert!(matches!(
            shell_quote_posix("bad\x1b[31m"),
            Err(SecurityError::DisallowedControlChar { byte: 0x1b })
        ));
        assert!(matches!(
            shell_quote_posix("bad\0null"),
            Err(SecurityError::DisallowedControlChar { byte: 0x00 })
        ));
    }

    #[test]
    fn builds_cd_command_with_double_dash_separator() {
        let cmd = build_cd_command(Path::new("-L")).unwrap();
        assert_eq!(cmd, "cd -- '-L'\r");
        assert!(!cmd.ends_with("\r\r"));

        let fish_cmd =
            build_cd_command_for_shell(Path::new("a\\';id;#"), ShellDialect::Fish).unwrap();
        assert_eq!(fish_cmd, "cd -- 'a\\\\\\';id;#'\r");
    }

    #[test]
    fn detects_shell_dialect_and_quotes_fish_backslash_payloads() {
        assert_eq!(
            ShellDialect::from_shell_path(Path::new("/usr/bin/fish")),
            ShellDialect::Fish
        );
        assert_eq!(ShellDialect::from_shell_str("fish"), ShellDialect::Fish);
        assert_eq!(
            ShellDialect::from_shell_path(Path::new("/bin/bash")),
            ShellDialect::Posix
        );
        assert_eq!(
            ShellDialect::from_shell_path(Path::new("/usr/bin/zsh")),
            ShellDialect::Posix
        );
        assert_eq!(ShellDialect::from_shell_str("-bash"), ShellDialect::Posix);
        assert_eq!(
            ShellDialect::from_shell_path(Path::new("/usr/bin/nu")),
            ShellDialect::Unsupported
        );
        assert_eq!(
            ShellDialect::from_shell_str("tcsh"),
            ShellDialect::Unsupported
        );
        assert_eq!(
            ShellDialect::from_shell_str("vim"),
            ShellDialect::Unsupported
        );
        assert_eq!(
            ShellDialect::from_shell_str("ssh"),
            ShellDialect::Unsupported
        );
        assert!(shell_quote("safe", ShellDialect::Unsupported).is_err());
        assert!(build_cd_command_for_shell(Path::new("/tmp"), ShellDialect::Unsupported).is_err());

        // Exact fish backslash-quote injection payload: `a\';id;#`
        assert_eq!(shell_quote_fish("a\\';id;#").unwrap(), "'a\\\\\\';id;#'");
        // Trailing backslash must not escape the closing single quote
        assert_eq!(shell_quote_fish("dir\\").unwrap(), "'dir\\\\'");
        assert!(shell_quote_fish("bad\nid").is_err());

        // If `fish` is installed on the host/CI runner, verify byte-for-byte round-trip execution
        if Command::new("fish").arg("--version").output().is_ok() {
            let payloads = [
                "a\\';id;#",
                "trailing\\",
                "foo\\'bar\\\\baz",
                "$(touch /tmp/zerta_fish_should_never_exist)",
                "`whoami`",
                "it's $HOME and (id)",
                "-rf",
                "unicode_日本語_🚀",
            ];
            for payload in payloads {
                let quoted = shell_quote_fish(payload).unwrap();
                let output = Command::new("fish")
                    .arg("--no-config")
                    .arg("-c")
                    .arg(format!("printf '%s' {quoted}"))
                    .output()
                    .expect("spawn fish");
                assert!(output.status.success(), "fish failed for {payload:?}");
                let round_tripped = String::from_utf8(output.stdout).unwrap();
                assert_eq!(
                    round_tripped, payload,
                    "fish round-trip mismatch for {payload:?}"
                );
            }
        }
    }

    #[test]
    fn validates_real_shell_and_rejects_non_executable() {
        let sh = validate_shell_binary(Path::new("/bin/sh")).unwrap();
        assert!(sh.is_file());

        let dir = tempfile::tempdir().unwrap();
        let non_exec = dir.path().join("not_a_shell.txt");
        std::fs::write(&non_exec, "hello").unwrap();
        assert!(validate_shell_binary(&non_exec).is_err());
        assert!(validate_shell_binary(dir.path()).is_err());
    }
}
