//! Direct Linux `/proc` CWD and foreground process tracker (zero `ps`/`lsof` subprocesses).

use std::path::PathBuf;

/// Result of inspecting a shell session's OS process metadata.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcSnapshot {
    pub cwd: Option<PathBuf>,
    pub foreground_process: Option<String>,
    pub detached_cwd_fallback: bool,
}

/// Parses the `tpgid` (foreground process group ID of the controlling terminal, field 8)
/// from Linux `/proc/<pid>/stat`.
///
/// Safely anchors on the **last** `')'` so process names containing spaces or nested
/// parentheses (e.g., `(Web Content)` or `(foo (bar))`) never corrupt field indices.
#[must_use]
pub fn parse_proc_stat_tpgid(stat_content: &str) -> Option<u32> {
    let close_paren = stat_content.rfind(')')?;
    let rest = stat_content.get(close_paren + 1..)?.trim();
    // Fields after `comm`:
    // 0: state, 1: ppid, 2: pgrp, 3: session, 4: tty_nr, 5: tpgid
    let tpgid_str = rest.split_whitespace().nth(5)?;
    let tpgid: i64 = tpgid_str.parse().ok()?;
    u32::try_from(tpgid).ok().filter(|&id| id > 0)
}

/// Sanitizes `/proc/<pid>/comm` content into a clean process name.
#[must_use]
pub fn parse_proc_comm(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Inspects a running shell session's CWD and foreground process name without spawning
/// any external binaries.
///
/// On Linux, prefers `pgrp_leader_hint` (from `MasterPty::process_group_leader()` /
/// `tcgetpgrp`), falling back to `/proc/<shell_pid>/stat`'s `tpgid`, then reads
/// `/proc/<fg_pid>/comm` and `/proc/<fg_pid>/cwd` (falling back to `/proc/<shell_pid>/cwd`
/// when a privileged foreground child blocks `/proc` access).
#[must_use]
pub fn inspect_process(shell_pid: u32, pgrp_leader_hint: Option<u32>) -> ProcSnapshot {
    #[cfg(target_os = "linux")]
    {
        inspect_linux_proc(shell_pid, pgrp_leader_hint)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (shell_pid, pgrp_leader_hint);
        ProcSnapshot {
            cwd: None,
            foreground_process: None,
            detached_cwd_fallback: true,
        }
    }
}

#[cfg(target_os = "linux")]
fn inspect_linux_proc(shell_pid: u32, pgrp_leader_hint: Option<u32>) -> ProcSnapshot {
    let stat_tpgid = std::fs::read_to_string(format!("/proc/{shell_pid}/stat"))
        .ok()
        .and_then(|s| parse_proc_stat_tpgid(&s));

    let fg_pid = pgrp_leader_hint
        .filter(|&pid| pid > 0)
        .or(stat_tpgid)
        .unwrap_or(shell_pid);

    let fg_comm = read_proc_comm(fg_pid).or_else(|| {
        if fg_pid != shell_pid {
            read_proc_comm(shell_pid)
        } else {
            None
        }
    });

    // Prefer foreground process CWD (tracks nested subshells like `bash` / `ranger`),
    // cleanly falling back to the root shell's CWD if the foreground child is unreadable (e.g. `sudo`).
    let cwd = read_proc_cwd(fg_pid).or_else(|| {
        if fg_pid != shell_pid {
            read_proc_cwd(shell_pid)
        } else {
            None
        }
    });

    ProcSnapshot {
        detached_cwd_fallback: cwd.is_none(),
        cwd,
        foreground_process: fg_comm,
    }
}

#[cfg(target_os = "linux")]
fn read_proc_comm(pid: u32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .and_then(|raw| parse_proc_comm(&raw))
}

#[cfg(target_os = "linux")]
fn read_proc_cwd(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tpgid_from_standard_and_tricky_proc_stat_lines() {
        let standard = "1234 (bash) S 1000 1234 1234 34816 5678 4194304 100 0 0 0 1 2 0 0";
        assert_eq!(parse_proc_stat_tpgid(standard), Some(5678));

        let with_spaces_and_parens = "999 (my (weird) proc) R 1 999 999 34817 4242 4194304 0 0 0 0";
        assert_eq!(parse_proc_stat_tpgid(with_spaces_and_parens), Some(4242));

        let no_tty = "10 (kworker/0:0) I 2 0 0 0 -1 69238880 0 0";
        assert_eq!(parse_proc_stat_tpgid(no_tty), None);

        assert_eq!(parse_proc_stat_tpgid("malformed"), None);
        assert_eq!(parse_proc_comm("nvim\n"), Some("nvim".to_owned()));
        assert_eq!(parse_proc_comm("   \n"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn inspects_current_process_cwd_and_name_on_linux() {
        let pid = std::process::id();
        let snap = inspect_process(pid, Some(pid));
        assert!(!snap.detached_cwd_fallback);
        assert!(snap.cwd.is_some());
        assert!(snap.foreground_process.is_some());
    }
}
