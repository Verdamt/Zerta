# Migration & Rollout Plan: `v0.1.9` → `v0.2.0` (and `0.2.x` Line)

> **Document Status:** `DRAFT PLAN` (authored during `v0.1.9` Stabilization Freeze)  
> **Guarantee:** Upgrading from `v0.1.9` to `v0.2.0` MUST NOT break any existing user configuration, shortcut table, theme, or SQLite state file.

---

## 1. Compatibility Contract (`0.1.9` → `0.2.0`)

| User Artifact | Path | `0.1.9 → 0.2.0` Behavior |
|---|---|---|
| Main config | `~/.config/zerta/config.toml` | **100% backward compatible.** New `[agent_guard]` table uses `#[serde(default)]`; existing files load without errors or forced rewrites. |
| Shortcuts | `~/.config/zerta/shortcuts.toml` | **100% backward compatible.** Uses `load_or_create_with_migration()` (`BUG-5`): any new `0.2.x` shortcut defaults append only when triggers are free; existing user bindings win on conflict with a GUI notice (`M6`). |
| Curated & custom themes | `~/.config/zerta/themes/` | **100% backward compatible.** All 5 curated themes + legacy `LayoutPreset` aliases remain supported. |
| Persistent state DB | `~/.local/share/zerta/state.db` | **Additive transactional migration (`v1 → v2`).** Existing `window_state`, `version_history`, and `kv_state` (including GPU backend cache) remain intact. |
| External agent configs | `~/.claude/settings.json`, `~/.bashrc`, `~/.zshrc` | **Strictly opt-in.** ZERTA **NEVER** modifies user shell rc files or `~/.claude/settings.json` automatically; users run an explicit CLI setup helper (`zerta hook install claude`) or copy a printed JSON snippet. |

---

## 2. Additive Config Additions Planned for `v0.2.0`

```toml
[agent_guard]
# Enables the local 0600 Unix-socket gate for agents launched inside ZERTA.
enabled = true
# Default approval modal timeout (seconds); expires fail-closed (DENY).
approval_timeout_secs = 30
# Optional path to custom defensive policy file (defaults to ~/.config/zerta/policy.toml).
policy_path = ""
# Play audio alert cue when a RequireApproval modal opens (respects Password Audio Mask).
approval_audio_alert = true
# Retention window for redacted local provenance timeline entries (days; 0 = RAM-only).
timeline_retention_days = 0
```

### Privacy & Persistence Discipline
- In **`v0.2.0`**, the HUD Timeline Feed defaults to **in-memory RAM only (`timeline_retention_days = 0`)** so no command history is unexpectedly persisted to disk.
- Persistent `history.db` / provenance logs (`v0.3.0`) will be **`0o600`**, opt-in (or short default retention `7–30 days`), paired with a per-tab **Incognito toggle** and **1-click Purge** in the RADAR/Privacy panel, acknowledging that `redact_text()` is best-effort.

---

## 3. Staged `0.2.x` – `0.4.0` Delivery Sequence (1 Release = 1 Goal)

| Release | Primary Objective | Concrete Deliverables |
|---|---|---|
| **`v0.2.0`** | **Claude Code Gate + Local IPC + Read-Only Timeline** | Milestone 0 live `claude` hook JSON verification · `$XDG_RUNTIME_DIR/zerta/session-*.sock` (`0600`, `SO_PEERCRED`, nonce, 64 KiB cap, rate limit) · `zerta hook claude-pretool` adapter (pass-through outside ZERTA, fail-closed `deny` inside ZERTA) · Approval modal (amber, countdown, audio cue) · Read-only Timeline Feed in Inspector Rail `RADAR` tab. |
| **`v0.2.1`** | **Multi-Agent Attribution + TOML Policy Engine + OSC 133** | `policy.toml` engine (argument normalization + risk categories) · PTY input tagging + opt-in shell `preexec` hook + **OSC 133** (upgrades `BUG-1` folder-click safety) · rootless `cgroup v2` scoping + `/proc` PPID fallback + `"flip to agent"` rule. |
| **`v0.2.2`** | **Daily-Driver Terminal Ergonomics & Guardrails** | **Split Panes** (horizontal/vertical, `TIOCSWINSZ` reflow, gold active pane) · **Opt-in Workspace Restore** (tabs, split layout & last CWD in `StateDb`, fresh shells, zero mux daemon) · **Scrollback Search (`Ctrl+Shift+/`)** + configurable scrollback (`1,000–500,000`) · **OSC 8 clickable URLs** · **Kitty Keyboard Protocol (`CSI u`)** (`Shift+Enter` newline in Claude Code / Neovim) · **Paste Guardrail** & **Production SSH Alert Mode**. |
| **`v0.3.0`** | **Gurita Lineage Graph, Perekam & Offline Globe Data** | Gurita collapsible graph (`root_id`), Agent Inspector · Unique-file `Perekam` per folder (`inotify`) · Socket→PID correlation (`/proc/<pid>/fd` + `/proc/net/tcp*` + `NETLINK_SOCK_DIAG`) · Optional offline Public Domain `IPtoASN` (`< 1.5 MB`) for 3D Globe · Opt-in `0600` `history.db` + Incognito + Purge · `--monitor-json`. |
| **`v0.4.0`** | **Optional `zerta-sensor` Enhanced Mode** | Separate opt-in helper binary per [`docs/ebpf-architecture-adr.md`](ebpf-architecture-adr.md) (`aya-rs` eBPF + `seccomp-notify` kernel enforcement + `FsRead` tracking + air-gapped mode toggle). |

---

## 4. Rollback & Safe Downgrade

If a user ever downgrades from `v0.2.0` back to `v0.1.9`:
1. `v0.1.9` `AppConfig` ignores unknown `[agent_guard]` TOML sections via standard `serde` deserialization (no startup crash).
2. `state.db` retains all `v1` tables unmodified (`window_state`, `version_history`, `kv_state`).
3. Removing the optional hook entry from `~/.claude/settings.json` (or uninstalling ZERTA so `ZERTA_SESSION_ID` is absent) immediately restores pass-through Claude Code behavior with zero lingering background daemons.
