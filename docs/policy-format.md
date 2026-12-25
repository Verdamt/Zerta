# ZERTA Defensive Policy Format & Risk Taxonomy (`policy.toml`)

> **Document Status:** `DRAFT SPECIFICATION` (authored during `v0.1.9` Stabilization Freeze — **not yet loaded by `0.1.x` binaries**)  
> **Target Release:** `v0.2.1` (TOML Policy Engine across agents & shells; Claude Code `v0.2.0` uses a minimal hardcoded subset of these exact risk categories)  
> **Location:** `~/.config/zerta/policy.toml` (optional; safe built-in defaults apply when absent)

---

## 1. Design Philosophy: Risk Categories Over Brittle String Globs

A naive policy file that matches raw command substrings such as `require_approval = ["curl * | sh"]` fails in practice because trivial variations bypass it (`curl -fsSL ... | bash`, `sh -c "$(curl ...)"`, `wget -qO- ... | zsh`, extra quoting, or line continuations).

Therefore, ZERTA's policy engine evaluates commands in **two stages**:

1. **Argument Normalization & Structural Parsing:**
   - Tokenize POSIX/fish command strings (handling single/double quotes, escapes, command separators `;`, `&&`, `||`, pipes `|`, command substitutions `$(...)` / backticks, and `sh -c` / `bash -c` wrappers).
   - Resolve leading wrappers (`env`, `nohup`, `nice`, `time`, `xargs`, `command`, `builtin`) to inspect the effective executable.
   - Normalize filesystem paths (expand `~`, `$HOME`, `$WORKSPACE`, collapse `.` and `..` lexically; canonicalize existing parents).
2. **Semantic Risk Category Evaluation:**
   - Rules match **named risk categories** (`category:*`) and normalized path/host sets, rather than relying solely on ad-hoc wildcard strings.
   - **Honest Framing:** Even normalized structural parsing is an **anti-accident heuristic**, not a formal shell interpreter or kernel sandbox. It stops accidental destructive commands and obvious risky tool calls; adversarial obfuscation requires kernel primitives (`v0.4.0`).

---

## 2. Three-Tier Safety Model & Fail-Closed Defaults

| Tier | Verdict | Behavior |
|---|---|---|
| **Tier 1** | `Safe` | Allowed automatically and logged to the timeline feed. |
| **Tier 2** | `Watch` | Allowed with a visible amber HUD notification and timeline badge. |
| **Tier 3** | `RequireApproval` | Pauses gated agent tool calls and opens the ZERTA approval modal (default action: **DENY**; timeout: **DENY**). |
| **Hard Deny** | `Blocked` | Denied immediately without prompting (valid only on gated hooks in `v0.2.x` or kernel enforcement in `v0.4.0`). |

### Fail-Closed Invariants
- If `~/.config/zerta/policy.toml` has a syntax or schema error: ZERTA surfaces a persistent red HUD error notice (`M6`) and falls back to **strict fail-closed defaults** for agent tool gates (requiring approval / denying destructive categories rather than disabling guardrails).
- Unanswered approval modals, hook timeouts, or IPC errors inside a ZERTA session always resolve to **`DENY` (`TOLAK`)**.
- Human keyboard input (`Origin::Human`) is **never blocked** by agent policy rules (only opt-in Paste Guardrails and Production SSH warnings in `v0.2.2` apply to human interaction).

---

## 3. Built-In Risk Category Taxonomy

| Category Identifier | Default Verdict (`Origin::Agent`) | Normalized Triggers (Examples) |
|---|---|---|
| `category:privilege_escalation` | `RequireApproval` | `sudo`, `doas`, `su`, `pkexec`, `chmod +s` / `u+s`, `setcap`, `visudo` |
| `category:recursive_delete` | `RequireApproval` | `rm` with `-r`/`-R`/`--recursive` targeting paths outside `$WORKSPACE` or matching `~`, `/`, `..`; `find ... -delete`; `shred` |
| `category:fetch_to_shell` | `RequireApproval` | Pipe or command substitution connecting `curl`/`wget`/`fetch` to `sh`/`bash`/`zsh`/`fish`/`python`/`perl`/`ruby`/`node`/`eval` |
| `category:git_remote_write` | `RequireApproval` | `git push` (all forms, especially `--force`/`-f`/`--delete`), `git remote set-url`, `gh release create`, `gh pr merge` |
| `category:credential_access` | `RequireApproval` | Read/write targeting `~/.ssh/**`, `~/.aws/**`, `~/.gnupg/**`, `~/.config/gh/**`, `~/.netrc`, `/etc/shadow`, `**/.env*` |
| `category:system_destructive` | `Blocked` (hook) / `RequireApproval` | `rm -rf /`, `rm -rf ~`, `chmod -R 777 /`, `chown -R ... /`, `mkfs*`, `dd of=/dev/*`, `fdisk`, `wipefs` |
| `category:package_publish` | `RequireApproval` | `cargo publish`, `npm publish`, `twine upload`, `docker push` |
| `category:workspace_write` | `Safe` | File edits or writes confined strictly inside `$WORKSPACE/**` (excluding `.git/hooks/**`) |
| `category:git_hook_write` | `RequireApproval` | Any write targeting `**/.git/hooks/**` or `**/.git/config` |
| `category:outbound_network` | `Watch` (or `RequireApproval` if strict) | `curl`, `wget`, `nc`, `ssh`, `scp`, `rsync` to non-allowlisted hosts |

---

## 4. Complete Draft `policy.toml` Schema (`schema_version = 1`)

```toml
schema_version = 1

[policy.defaults]
# Applies when an approval modal times out or a gated hook encounters an error.
on_timeout = "deny"
on_hook_error = "deny"
approval_timeout_secs = 30
# Only enforce hook gates for processes running inside a ZERTA session by default.
strict_global_hooks = false

[policy.rate_limit]
approval_burst = 3
approval_refill_secs = 5
max_pending_queue = 8

[policy.fs]
# Paths relative to active tab workspace root ($WORKSPACE) or user home (~).
allow_write = [
  "$WORKSPACE/**",
]
require_approval_write = [
  "$WORKSPACE/.git/hooks/**",
  "$WORKSPACE/.git/config",
]
deny_write = [
  "~/.ssh/**",
  "~/.gnupg/**",
  "/etc/**",
  "/usr/**",
]
require_approval_read = [
  "~/.ssh/id_*",
  "~/.aws/credentials",
  "~/.netrc",
]

[policy.net]
# Used for Watch/RequireApproval classification on normalized command URLs & net edges.
allow_hosts = [
  "api.anthropic.com",
  "github.com",
  "crates.io",
  "registry.npmjs.org",
]
default_unlisted = "watch" # "safe" | "watch" | "require_approval"

[policy.exec]
watch = [
  "category:outbound_network",
]
require_approval = [
  "category:privilege_escalation",
  "category:recursive_delete",
  "category:fetch_to_shell",
  "category:git_remote_write",
  "category:credential_access",
  "category:git_hook_write",
  "category:package_publish",
]
block_if_agent = [
  "category:system_destructive",
]
# Optional exact binary overrides (never raw shell globs).
extra_require_approval_bins = []
```

---

## 5. Evaluation Precedence (Most Restrictive Wins)

When a single command or tool call matches multiple rules (e.g., `sudo rm -rf ~/.ssh` inside `$WORKSPACE`), the engine combines all matching rules using **most-restrictive-wins** precedence:

```text
Blocked  >  RequireApproval  >  Watch  >  Safe
```

1. Any `block_if_agent` / `deny_write` match → **`Blocked`** (on gated hooks) or **`RequireApproval`** (if passive observation only, never mislabeled as blocked).
2. Otherwise, any `require_approval` / `require_approval_write` / `require_approval_read` match → **`RequireApproval`**.
3. Otherwise, any `watch` / unlisted network match → **`Watch`**.
4. Otherwise, if explicitly within `allow_write` / safe read-only workspace command → **`Safe`**.
5. If an agent command cannot be parsed cleanly (e.g. heavily nested obfuscated eval/base64 pipeline) → **`Watch`** (or `RequireApproval` in strict mode) with reason `"unparseable/obfuscated shell construct"`.
