use crate::error::SecurityError;
use std::path::{Path, PathBuf};

/// Quotes an arbitrary string for safe insertion into a POSIX shell (`sh`, `bash`, `zsh`, `fish`).
///
/// Rejects ASCII control characters (`0x00..=0x1F` and `0x7F`, including `\r`, `\n`, `\0`, and ESC)
/// so crafted filenames can never inject a second command or terminal escape sequence.
/// All other characters are wrapped in single quotes with internal `'` escaped as `'\''`.
pub fn shell_quote_posix(input: &str) -> Result<String, SecurityError> {
    for byte in input.bytes() {
        if byte < 0x20 || byte == 0x7f {
            return Err(SecurityError::DisallowedControlChar { byte });
        }
    }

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

/// Safely quotes a filesystem path for insertion into the active terminal (`Shift+Click` / FuzzyFinder).
pub fn quote_path_for_terminal(path: &Path) -> Result<String, SecurityError> {
    let raw = path
        .to_str()
        .ok_or_else(|| SecurityError::NonUtf8Path(path.to_path_buf()))?;
    shell_quote_posix(raw)
}

/// Builds a command-injection-safe `cd` command for CWD-synchronized directory clicks.
///
/// Uses `--` so directory names beginning with `-` cannot be interpreted as `cd` flags.
pub fn build_cd_command(dir: &Path) -> Result<String, SecurityError> {
    let quoted = quote_path_for_terminal(dir)?;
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
