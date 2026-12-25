# ZERTA Process & Command Attribution Specification

> **Document Status:** `DRAFT SPECIFICATION` (authored during `v0.1.9` Stabilization Freeze — **no runtime implementation exists in `0.1.x` binaries**)  
> **Target Release:** `v0.2.1` (Generic Multi-Agent Attribution + OSC 133 Shell Integration)  
> **Platform Scope:** Linux-first (`cgroup v2` rootless user delegation + `/proc`)

---

## 1. Problem Statement

ZERTA owns every PTY master file descriptor, so every byte sent *from the keyboard* passes through ZERTA. However, once a user launches an AI agent (e.g., typing `claude`, `aider`, `codex`, or `opencode` in a shell), that agent spawns subprocesses directly via `fork`/`exec` without going back through PTY keyboard input.

Attribution therefore fuses **three independent signals** into a single deterministic `Origin` label (`Human`, `Agent { id, parent_id, root_id }`, or `Unknown`).

---

## 2. The Three Attribution Signals

### Signal 1 — PTY Input Source (Strongest for Interactive Origin)
- **Keyboard / mouse paste input into `TerminalManager`:** tagged `Origin::Human` (already owned in-process by ZERTA at zero extra OS cost).
- **Local `0600` control socket (`zerta exec --agent <id> ...`, future opt-in):** tagged explicitly `Origin::Agent { id, parent_id: None, root_id: id }`.
- **Claude Code / Agent Hook IPC (`v0.2.0`):** carries explicit `adapter` + `session_id` + kernel-verified `SO_PEERCRED` `peer_pid` → tagged `Origin::Agent { id: "<adapter>:<agent_pid>", ... }`.

### Signal 2 — Shell Preexec Hook + OSC 133 Prompt Integration (Most Practical)
- Opt-in shell integration scripts shipped in ZERTA (`zerta-shell-hook.bash`, `zerta-shell-hook.zsh`, `zerta-shell-hook.fish`).
- Emits standard **OSC 133** prompt markers (`A` prompt start, `B` command start, `C` command executed, `D;<exit>` command finished):
  - Bonus benefit: immediately upgrades `BUG-1` folder-click safety from a conservative grid heuristic to exact shell prompt state!
- On command execution (`preexec` / `DEBUG` trap), sends a tiny `< 1 KiB` NDJSON packet over the `0600` per-session Unix socket:
  ```json
  {
    "proto": 1,
    "kind": "shell_preexec",
    "session_id": "zrt_...",
    "cmd_id": 42,
    "pid": 18421,
    "ppid": 18300,
    "cwd": "/workspace/project",
    "argv": ["cargo", "test"],
    "agent_env": null
  }
  ```
- Latency budget: **`< 1 ms`** per interactive command (non-blocking fire-and-forget socket send with `100 ms` timeout; zero impact if socket is absent).

### Signal 3 — Rootless `cgroup v2` Delegation & `/proc` Ancestry (Fallback)
- **Rootless `cgroup v2` scoping:** when ZERTA launches or wraps an agent via `systemd-run --user --scope --unit=zerta-agent-<id>` (when user systemd/cgroup v2 delegation is available), all descendant subprocesses automatically inherit that cgroup path regardless of `setsid`, daemonization, or `env` scrubbing. Reading `/sys/fs/cgroup/.../cgroup.procs` yields instant rootless attribution without eBPF.
- **`/proc/<pid>/stat` PPID walk (universal Linux fallback):** when cgroup delegation is unavailable (e.g., containers or non-systemd distros), ZERTA walks `ppid` upward from `/proc/<pid>/stat` (reusing ZERTA's existing `/proc` stat parser in `zerta-terminal`) until hitting a known `Agent` ancestor, a PTY tab shell leader (`Origin::Human`), or PID 1 (`Origin::Unknown`).

---

## 3. Resolution Precedence (1 → 6, Fail-Closed)

When classifying any observed event or process `P`, ZERTA evaluates signals strictly in this order and stops at the first verified match:

| Priority | Source | Resulting Origin | Verification Requirement |
|---:|---|---|---|
| **1** | **Control / Agent Hook Unix Socket** | `Origin::Agent { id, ... }` | `SO_PEERCRED` UID match + valid session HMAC nonce |
| **2** | **Signed Environment Variable (`ZERTA_AGENT_ID` + `ZERTA_AGENT_SIG`)** | `Origin::Agent { id, ... }` | Valid HMAC-SHA256 using ZERTA's per-session secret key (prevents trivial fake labels) |
| **3** | **Rootless `cgroup v2` Agent Scope** | `Origin::Agent` (inherited `root_id`) | `/proc/<pid>/cgroup` matches a ZERTA-created `zerta-agent-<id>.scope` |
| **4** | **Shell Preexec Hook** | `Origin::Human` or inherited `Origin::Agent` | `SO_PEERCRED` match + `peer_pid` descends from tab PTY leader |
| **5** | **`/proc/<pid>/stat` PPID Ancestry Walk** | Nearest known ancestor's `Origin` | Bounded walk (`max_depth = 32`), checking start-time (`starttime`) against PID reuse |
| **6** | **No match** | **`Origin::Unknown`** | **Never** silently label unresolved processes as `Origin::Human` |

---

## 4. The `"Flip to Agent"` Rule

In normal usage, the human types `claude` (or `aider`, `codex`, `opencode`) directly in a human shell. Without a transition rule, the entire agent tree would remain mislabeled as `Origin::Human`.

**Rule:**
- ZERTA maintains a configurable list of agent binary matchers (`agent_binaries = ["claude", "codex", "aider", "opencode", "goose"]` in `config.toml`, matching canonical basename or `node`/`python` script argv[1]).
- Whenever a `Human`-rooted process executes a matching agent binary with PID `P`:
  1. Node `P` flips to `Origin::Agent { id: "<name>:<P>", parent_id: None, root_id: "<name>:<P>" }`.
  2. All subsequent descendants of `P` inherit `root_id = "<name>:<P>"` (via cgroup scope, hook, or PPID ancestry).
  3. If an existing `Agent` spawns another matching agent binary `Q`, `Q` receives `parent_id = Some(P.id)` while preserving `root_id = P.root_id`.

---

## 5. Hard Problems & Performance Budgets (Honest Analysis)

### Hard Problem 1: Attribution Spoofing
- **Attack:** A determined malicious process can `unset ZERTA_AGENT_ID`, fork/orphan itself to PID 1 (`setsid` double-fork), or move itself out of a user cgroup if allowed by host permissions.
- **Mitigations in `0.2.x`:**
  - HMAC-signed `ZERTA_AGENT_SIG` prevents unprivileged forging of another agent's identity.
  - Double-forked orphans detached from PTY ancestry fall back to `Origin::Unknown` (never silently `Human`).
  - Only ZERTA creates `zerta-agent-*.scope` units.
- **Honest Limit:** Complete anti-tamper attribution requires kernel-enforced eBPF / LSM tracking (`v0.4.0` optional `zerta-sensor`).

### Hard Problem 2: Performance & CPU Overhead
- **Preexec hook:** `< 1 ms` per command (event-driven, zero idle CPU).
- **`/proc` ancestry & process polling:** adaptive cadence — **0 Hz when no agent is active** in any tab; up to **2–5 Hz** (capped at `<= 10 Hz` bursts) ONLY while an agent process is live, executed exclusively inside `tokio::task::spawn_blocking`.
- **Target Budget:** **`< 5%` CPU idle**, **`< 2%` average overhead per command**.
