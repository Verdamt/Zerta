# ADR-001: Optional Kernel Telemetry & Enforcement (`v0.4.0`) vs `#![forbid(unsafe_code)]`

> **Document Status:** `DRAFT ADR` (authored during `v0.1.9` Stabilization Freeze — **no implementation in `0.1.x`–`0.3.x`**)  
> **Decision Horizon:** `v0.4.0` (Enhanced Mode: eBPF `aya-rs`, `fanotify`, `seccomp-notify`)

---

## 1. Context & Architectural Tension

Across `v0.1.0`–`v0.1.9`, ZERTA enforces two foundational security invariants across all **9 workspace crates**:

1. **`#![forbid(unsafe_code)]`** in every workspace crate (`0` `unsafe` blocks in ZERTA source).
2. **100% Rootless Execution:** the desktop binary `zerta` runs as an unprivileged user with zero Linux capabilities (`CAP_BPF`, `CAP_SYS_ADMIN`, `CAP_PERFMON` are never granted to the GUI/renderer/PTY binary).

In `v0.4.0`, ZERTA plans an optional **Enhanced Mode** providing:
- Real-time kernel `sched_process_exec` / `sched_process_fork` attribution (immune to `/proc` short-lived process races `< 250 ms`).
- Kernel `openat` / `connect` file-read and network telemetry (enabling true `FsRead` provenance edges).
- True kernel-enforced `Blocked` verdicts via `seccomp-notify` or eBPF LSM.

Directly embedding eBPF / `seccomp-notify` inside the `zerta` GUI binary would conflict with both invariants: it would either force `unsafe` code / FFI bindings into core crates, or require granting elevated Linux capabilities (`CAP_BPF`, `CAP_PERFMON`) to a large desktop binary containing `egui`, `wgpu`, PDF/SVG decoders, and a PTY emulator.

---

## 2. Options Evaluated

### Option A — Separate Opt-In Helper Binary (`zerta-sensor`) **[RECOMMENDED]**
Split privileged kernel telemetry/enforcement into a tiny, standalone, opt-in workspace/companion binary (`zerta-sensor`) that communicates with `zerta` over a dedicated `0o600` Unix domain socket (`$XDG_RUNTIME_DIR/zerta/sensor.sock`).

- **Pros:**
  - **All 9 core ZERTA crates keep `#![forbid(unsafe_code)]` permanently.**
  - **Least privilege:** `CAP_BPF` / `CAP_PERFMON` (or systemd socket-activated helper privilege) lives strictly on the minimal `zerta-sensor` binary — NEVER on `zerta` (which holds GPU drivers, `hayro`, `resvg`, and user terminal state).
  - **Zero burden for rootless users:** default installations ship and run without `zerta-sensor`; ZERTA degrades gracefully to rootless `0.2.x`/`0.3.x` hooks + `/proc` + `inotify`.
  - Independent security audit boundary (`< 1,500` LOC helper vs `> 25,000` LOC desktop app).
- **Cons:**
  - Requires packaging/installing a second optional binary and documenting capability setup (`setcap` or systemd user/system unit).
  - Adds a clean versioned Unix-socket protocol between `zerta-sensor` and `zerta`.

### Option B — In-Process Cargo Feature Flag (`--features ebpf`)
Compile `aya` / `seccomp` directly into `zerta-app` behind a feature flag.

- **Pros:**
  - Single binary distribution.
- **Cons:**
  - **Violates least privilege:** granting `CAP_BPF` / `CAP_SYS_ADMIN` to the entire GUI + `wgpu` + `image`/`hayro`/`resvg` binary drastically widens the privilege-escalation blast radius.
  - Erodes ZERTA's clear `#![forbid(unsafe_code)]` guarantee across the main binary.
  - Complicates CI builds, `.deb`/AppImage packaging, and `cargo deny` auditing for default rootless users.

### Option C — Stay Rootless Permanently (Never Add Kernel Enforcement)
Rely exclusively on agent hooks (`PreToolUse`), shell preexec hooks, `cgroup v2`, `/proc`, and `inotify`.

- **Pros:**
  - Zero privileged code and minimal maintenance complexity for a solo developer.
- **Cons:**
  - Cannot close short-lived `< 250 ms` subprocess gaps, cannot observe `FsRead` syscalls accurately, and cannot truthfully enforce `Blocked` verdicts against non-hooked binaries.

---

## 3. Recommended Decision

Adopt **Option A (`zerta-sensor` separate opt-in helper binary)** for `v0.4.0`, while keeping **Option C (pure rootless)** as the permanent first-class default mode for all users in `0.2.x`, `0.3.x`, and `0.4.0+`.

### Guardrails for `v0.4.0` Implementation
1. `zerta` MUST NEVER request `sudo`, `pkexec`, or elevated capabilities at runtime.
2. `zerta-sensor` MUST validate `SO_PEERCRED` (allowing only the owning operator's UID) and scope kernel monitoring exclusively to cgroups/PID trees rooted inside ZERTA tabs.
3. The HUD MUST display the active telemetry tier honestly:
   - `ROOTLESS (HOOK + /PROC)` — default (`0.2.x`–`0.4.0+`)
   - `ENHANCED (ZERTA-SENSOR eBPF)` — only when connected to a live verified `zerta-sensor` instance.
4. Any `unsafe` required for eBPF/kernel interfaces MUST be isolated strictly inside the separate `zerta-sensor` crate/binary and documented with per-block `// SAFETY:` invariants, keeping all 9 core ZERTA crates strictly `#![forbid(unsafe_code)]`.
