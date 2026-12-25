# ZERTA Causal Provenance Model, Local IPC & Claude Code Hook Protocol

> **Document Status:** `DRAFT SPECIFICATION` (authored during `v0.1.9` Stabilization Freeze — **no runtime implementation exists in `0.1.x` binaries**)  
> **Target Releases:** `v0.2.0` (Claude Code `PreToolUse` Gate + Local IPC + Read-Only Timeline) · `v0.3.0` (Gurita Lineage Graph & Unique-File Recorder) · `v0.4.0` (Optional Kernel Enforcement)  
> **Platform Scope:** Linux-first (`SO_PEERCRED`, `/proc`, `inotify`, `cgroup v2`)

---

## 1. Operational Positioning & Honest Framing

ZERTA's `0.2.x` architecture separates two distinct problems:

1. **Attribution (Labeling):** *"Did this action originate from the human operator or from an AI agent?"* (specified in [`docs/attribution.md`](attribution.md))
2. **Causal Lineage & Gating (This Document):** *"If an agent triggered this action: what is its causal chain, what files/hosts did it touch, and should ZERTA log, warn, or require explicit human approval before proceeding?"*

### Mandatory Honesty Rules
- **Scope:** ZERTA only observes agents and subprocesses launched **inside ZERTA PTY sessions**. It is not a host-wide EDR/AV.
- **Safety Net, Not Kernel Sandbox (`0.2.x`–`0.3.x`):** *"Agents bring their own guardrails; ZERTA acts as the CCTV and the doorbell."* Determined malicious code can bypass user-space hooks or environment variables. Kernel-level enforcement (`seccomp-notify` / eBPF LSM) is deferred to opt-in `v0.4.0` ([`docs/ebpf-architecture-adr.md`](ebpf-architecture-adr.md)).
- **Honest Verdict Labels:** UI badges may display **`BLOCKED`** *only* when execution was genuinely prevented (either via a hook adapter returning `deny` before tool execution, or via `v0.4.0` kernel enforcement). Passive alerts without interception MUST be labeled **`WATCH`** or **`DETECTED`**.
- **Network Posture:** Local IPC uses **Unix domain sockets (`AF_UNIX`, mode `0600`)** under `$XDG_RUNTIME_DIR/zerta/`. ZERTA maintains **zero listening network ports (`0` TCP / `0` UDP)** across all `0.2.x+` releases.

---

## 2. Core Data Schema (`Node`, `Edge`, `Verdict`)

All structs below are designed for `#![forbid(unsafe_code)]` Rust serialization (`serde`) and additive persistence.

```rust
/// Monotonic unique identifier within a ZERTA runtime session.
pub type EventId = u64;

/// Who originated a process or tool invocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    Human,
    Agent {
        /// Logical agent instance identifier (e.g., "claude:48210" or user-supplied label).
        id: String,
        /// Immediate parent agent ID if spawned by another agent (subagent chaining).
        parent_id: Option<String>,
        /// Top-most agent ID that initiated the causal tree (used for HUD collapse/filter).
        root_id: String,
    },
    /// Default fail-closed label when attribution cannot be proven (never silently mapped to Human).
    Unknown,
}

/// Process or structured tool execution vertex in the Gurita causal graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceNode {
    pub node_id: EventId,
    pub tab_slot: usize,
    pub pid: u32,
    pub tid: Option<u32>,
    pub ppid: Option<u32>,
    pub argv: Vec<String>,
    pub cwd: PathBuf,
    pub origin: Origin,
    pub cgroup_path: Option<String>,
    pub start_ts_ms: i64,
    pub end_ts_ms: Option<i64>,
    pub exit_code: Option<i32>,
}

/// Directed causal or resource-access edge attached to a `ProvenanceNode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EdgeKind {
    Fork { child_pid: u32 },
    Exec { binary: String, argv: Vec<String> },
    /// Structured AI agent tool call intercepted before execution (v0.2.0 Claude Code hook).
    AgentToolCall {
        adapter: String,         // e.g. "claude-code"
        tool_name: String,       // e.g. "Bash", "Write", "Edit"
        tool_use_id: String,
        summary: String,         // redacted human-readable summary
    },
    Net { addr: String, port: u16, proto: String },
    FsWrite { path: PathBuf, mode: String },
    /// Deferred to optional v0.4.0 sensor (requires eBPF/fanotify).
    FsRead { path: PathBuf, mode: String },
    Ipc { peer_pid: Option<u32>, socket_inode: u64 },
}

/// Safety verdict evaluated per edge (never per static node).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "level", rename_all = "snake_case")]
pub enum Verdict {
    /// Tier 1 (Safe): recorded silently in the timeline feed.
    Safe,
    /// Tier 2 (Watch): recorded + amber HUD notification banner.
    Watch { category: String, reason: String },
    /// Tier 3 (RequireApproval): pauses gated hook & opens HUD approval modal.
    RequireApproval { category: String, reason: String },
    /// Action genuinely prevented (hook denial in v0.2.0+ or kernel enforcement in v0.4.0+).
    Blocked { category: String, reason: String, enforced_by: String },
}
```

### Root-ID Collapse Invariant
Every edge carries the `root_id` of its originating agent so the HUD Agent Inspector and Gurita graph (`v0.3.0`) can answer in `O(n)` per session:
> *"Show every tool call, subprocess, network endpoint, and unique modified file caused by `claude:48210` since launch."*

---

## 3. Local Unix Domain Socket IPC Protocol (`$XDG_RUNTIME_DIR/zerta/`)

### 3.1 Directory & Socket Separation
ZERTA creates `$XDG_RUNTIME_DIR/zerta/` with strict **`0o700`** directory permissions (rejecting symlinked or non-user-owned directories; fallback only to a `0o700` per-UID temp dir if `XDG_RUNTIME_DIR` is unset).

Two distinct socket classes are separated by privilege and lifecycle:

| Socket Path | Mode | Purpose | Lifecycle |
|---|---|---|---|
| `session-<session_id>.sock` | `0o600` | Per-PTY-tab hook & preexec events (`PreToolUse`, `preexec`) | Created per ZERTA window/session; unlinked cleanly on exit + stale cleanup on boot |
| `app-<pid>.sock` | `0o600` | Explicit local CLI dispatch (future `zerta exec --agent <id>`) | Opt-in; disabled unless explicitly enabled in `config.toml` |

### 3.2 Mandatory IPC Hardening Controls
Every incoming Unix socket connection MUST pass all 6 checks before parsing JSON:

1. **Peer Credential Verification (`SO_PEERCRED`):**
   - Reject immediately unless `peer_uid == geteuid()`.
   - Record `peer_pid` from the kernel (never trust a self-reported PID in JSON without comparing against `peer_pid` / process ancestry).
2. **Per-Session Nonce Authentication (`ZERTA_HOOK_NONCE`):**
   - ZERTA injects `ZERTA_SESSION_ID` and a random 256-bit hex `ZERTA_HOOK_NONCE` into PTY child environments.
   - Hook clients compute `HMAC-SHA256(key = nonce, msg = canonical_request_body)` (or present the session token on `0600` local socket) so unrelated user processes outside ZERTA cannot spoof approval popups.
3. **Strict Message Framing & Payload Cap:**
   - Single newline-delimited JSON (`NDJSON`) request → single `NDJSON` response.
   - Hard cap: **`64 KiB`** per request (`Read::take(65_537)`); oversized payloads immediately close the connection and return `deny` on gated hooks.
4. **Strict Timeouts:**
   - IPC read/write timeout for non-interactive events (`preexec`, `Safe`, `Watch`): **`250 ms`**.
   - Interactive approval gate wait (`RequireApproval`): configurable, default **`30 s`**. Timeout resolves **fail-closed (`deny`)** with a clear HUD notice.
5. **Approval Popup Rate-Limiting (Anti-Alert-Fatigue):**
   - Token bucket per `root_id` (default: burst `3` popups, refill `1 / 5s`, max queue depth `8`).
   - Duplicate identical `(root_id, tool_name, normalized_target)` requests arriving while an approval modal is pending are coalesced or denied cleanly instead of flooding the screen.
6. **Best-Effort Secret Redaction:**
   - All stored timeline summaries, modal command previews, and audit logs pass through `zerta_security::redact_text()` before display or disk persistence.

### 3.3 Wire Protocol (`v1`)

**Request (Hook Client → ZERTA):**
```json
{
  "proto": 1,
  "kind": "agent_pre_tool_use",
  "session_id": "zrt_9f2a4c...",
  "tab_hint": 0,
  "hmac": "a1b2c3...",
  "adapter": "claude-code",
  "payload": {
    "session_id": "cc_abc123",
    "cwd": "/path/to/repo",
    "hook_event_name": "PreToolUse",
    "tool_name": "Bash",
    "tool_use_id": "toolu_01XYZ",
    "tool_input": { "command": "git push origin main" }
  }
}
```

**Response (ZERTA → Hook Client):**
```json
{
  "proto": 1,
  "decision": "deny",
  "verdict_level": "blocked",
  "category": "git_remote_write",
  "reason": "Operator denied `git push origin main` in ZERTA approval gate (timeout=30s)."
}
```

---

## 4. First Agent Adapter: Claude Code `PreToolUse` Hook (`v0.2.0`)

### 4.1 Verified Claude Code Hook Contract
*Schema basis: Anthropic Claude Code Hooks specification (`PreToolUse` stdin/stdout JSON). Live round-trip integration against a local `claude` CLI binary is scheduled as Milestone 0 of `v0.2.0`.*

**Input received on `stdin` from Claude Code:**
```json
{
  "session_id": "string",
  "transcript_path": "string",
  "cwd": "string",
  "permission_mode": "default",
  "hook_event_name": "PreToolUse",
  "tool_name": "Bash",
  "tool_use_id": "toolu_...",
  "tool_input": {
    "command": "rm -rf build/"
  }
}
```

**Output emitted on `stdout` (exit code `0`) by `zerta-hook-claude`:**
```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "allow",
    "permissionDecisionReason": "Allowed by ZERTA policy (tier: safe)."
  }
}
```

### 4.2 Strict Session Scoping & Fail-Closed Matrix

The lightweight adapter (`zerta hook claude-pretool` subcommand invoked from `~/.claude/settings.json`, installed **only when the user explicitly opts in**) MUST obey this exact decision table:

| Execution Context | Condition | Adapter Behavior |
|---|---|---|
| **Outside ZERTA** (`ZERTA_SESSION_ID` unset) | Default (`strict_global = false`) | **Pass-through:** exit `0` with empty stdout (zero interference in GNOME Terminal, tmux, VS Code, SSH). |
| **Inside ZERTA** (`ZERTA_SESSION_ID` set) | Policy evaluates `Safe` | Log event to timeline; emit `permissionDecision: "allow"` (exit `0`). |
| **Inside ZERTA** | Policy evaluates `Watch` | Log + amber HUD toast; emit `permissionDecision: "allow"` (exit `0`). |
| **Inside ZERTA** | Policy evaluates `RequireApproval` & user clicks **APPROVE** | Log approval; emit `permissionDecision: "allow"` (exit `0`). |
| **Inside ZERTA** | Policy evaluates `RequireApproval` & user clicks **DENY** | Log `Blocked (enforced_by: "claude-hook")`; emit `permissionDecision: "deny"` with reason (exit `0`). |
| **Inside ZERTA** | **Timeout (30s)** / **Socket unreachable** / **Hook JSON error** / **ZERTA busy** | **Fail-closed `TOLAK`:** emit `permissionDecision: "deny"` explaining the failure/timeout (never fail open inside ZERTA). |

### 4.3 Mandatory Operator Alerting (Zero Silent Timeouts)
Whenever a `RequireApproval` popup opens, ZERTA MUST trigger:
1. High-contrast **amber modal overlay** with focused **DENY** default button (`Esc` = Deny; explicit click or dedicated confirm chord = Approve).
2. Visible countdown progress bar (`30s → 0s`) and top-bar/status-strip flashing indicator if another modal is open.
3. Optional audio alert cue (`AudioCue::Alarm` / `AudioCue::Info` when audio is enabled and Password Audio Mask is off).

---

## 5. Unique-File Recorder (`Perekam`, Target `v0.3.0`)

To avoid overwhelming the HUD with hundreds of duplicate `inotify` events during builds:

- **Deduplication Key:** `(root_id, canonical_path)` with an access bitmask (`READ = 0x1`, `WRITE = 0x2`, `CREATE = 0x4`, `DELETE = 0x8`).
- **Folder Summarization:** Grouped by parent directory relative to workspace root (e.g., `crates/ui/ (4 modified)`, `docs/ (2 created)`), expandable on click to list unique filenames.
- **Noise Ignore List (configurable):** `.git/index.lock`, `.git/objects/**`, `target/**`, `node_modules/**`, `__pycache__/**`, `*.swp`, `.*.tmp.*`.
- **Honest Rootless Caveat:** In `v0.3.0`, `Perekam` uses `notify` (`inotify`) on the active workspace — it reports *files modified in the workspace while an agent was active*, NOT kernel-attributed per-PID `openat()` read/write tracking (which requires optional `v0.4.0` `zerta-sensor`).
