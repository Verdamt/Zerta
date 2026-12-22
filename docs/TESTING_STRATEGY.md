# ZERTA — Testing, Verification & Benchmarking Strategy

**Document Status:** Initial Baseline (Phase 3 — Quality Assurance Design)  
**Core Rule:** Never claim verification without running the actual checks; never fabricate benchmark numbers; report exact verified scope honestly.

---

## 1. Testing Pyramid & Automation Scope

| Layer | Scope | Execution Environment | Trigger |
|---|---|---|---|
| **Static Analysis & Policy** | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo audit`, `cargo deny check` | Local & CI | Every PR / phase gate |
| **Unit & Property Tests** | Pure domain logic across all 9 library crates (zero display server required) | Headless sandbox | Every code change |
| **Integration Tests** | Real PTY lifecycle, multi-tab isolation, `/proc` readers, FS watcher, SQLite state migrations, config round-trip | Headless Linux | Phase milestones & PRs |
| **Security Adversarial Tests** | Shell injection payloads, symlink/FIFO traps, oversized files, malformed JSON/TOML, zero open sockets check | Headless Linux | Every security/FS/terminal edit |
| **Visual Parity & Regression** | Offscreen rendering / screenshot comparisons against `edex-ui-reference/media/screenshot_*.png` across themes & aspect ratios | Wayland / Xvfb / Software wgpu | Phases 4, 6, 7, 8 |
| **Performance Benchmarks** | Deterministic microbenchmarks + live RSS/PSS/CPU/startup telemetry on constrained Linux hardware | Target Linux workstation | Phases 5, 6, 8 |

---

## 2. Crate-by-Crate Unit & Property Test Plan

### `zerta-core`
- **ANSI Color Filter Math**: Golden test vectors verifying `grayscale().mix(theme, 0.3)` and all 12 `ColorFilterOp` ops (`negate`, `rotate`, `saturate`, `desaturate`, `lighten`, `darken`, `whiten`, `blacken`, `fade`, `opaquer`, `mix`) match `color@3.2.1` outputs within ±1 RGB channel.
- **RingSeries**: Wrap-around indexing, min/max tracking, monotonic timestamp handling, zero allocations on push.
- **StateDb (SQLite)**: Schema migration from empty DB, idempotent re-open, window state persistence, version log first/last seen updates, corrupt DB recovery.

### `zerta-configuration`
- **All 21 Built-In Themes**: Parse validation + verification that every theme resolves valid RGB values, cursor style, terminal palette (including `nord` bright colors), and `LayoutPreset`.
- **Legacy JSON Importer**: Import all 21 reference JSON themes from `edex-ui-reference/src/assets/themes/` and verify exact mapping of all 6 `injectCSS` patterns to `LayoutPreset`, while stripping unknown/arbitrary CSS safely.
- **Atomic Config Save**: Simulated crash/invalid TOML rejection without corrupting existing `config.toml`.

### `zerta-security`
- **Shell Quoting Fuzz/Property Tests**: Verify `shell_quote_posix` neutralizes:
  - `foo"; id; #`, `$(touch /tmp/pwn)`, `` `whoami` ``, `a'b'c`, `-rf`, `--help`, leading/trailing whitespace, Unicode, newlines (`\n`/`\r`), ANSI escape sequences (`\x1b[31m`), null bytes.
  - Execute quoted strings inside a sandboxed `sh -c "printf '%s' <quoted>"` integration test to prove **exact byte-for-byte argument round-trip** with zero shell evaluation!
- **File Open Guards**: Reject FIFOs (`mkfifo`), symlink cycles (`a -> b -> a`), non-existent targets, and files exceeding `max_bytes`; enforce UTF-8 / binary check cleanly.
- **Log Redactor**: Confirm sensitive env vars and tokens are masked before reaching log sinks.

### `zerta-terminal`
- **PTY Integration Suite**:
  - Spawn `/bin/sh` or `/bin/bash`, write `echo ZERTA_OK\r`, verify grid cells contain `ZERTA_OK`.
  - Verify `resize(120, 40)` updates `tput cols` / `tput lines` inside child shell.
  - Verify 256-color and 24-bit TrueColor SGR sequences (`\x1b[38;2;170;207;209m`) resolve exact cell colors.
  - Verify scrollback holds 1,500 lines and clamps cleanly without unbounded growth.
  - Verify 5 concurrent tabs operate independently and closing tabs 1–4 cleans up child processes (no zombie processes left in `/proc`).
  - Verify Linux `/proc/<pid>/cwd` tracks `cd /tmp` accurately and foreground process updates when running `sleep 2`.

### `zerta-system_monitor` & `zerta-network_monitor`
- **Fixture-Based `/proc` & `/sys` Parsers**: Unit tests with synthetic `/proc/meminfo`, `/proc/stat`, `/proc/uptime`, `/proc/net/tcp`, `/proc/net/tcp6`, `/sys/class/power_supply/*`, `/sys/class/dmi/id/*` fixtures covering edge cases (desktop with no battery, 1-core CPU, 64-core CPU, `free + used != total`, offline interfaces, IPv6 peers).
- **RAM 440-Dot Quantization**: Assert `active_dots + available_dots + free_dots == 440` for all valid and edge-case memory ratios (0%, 100%, rounding boundaries, zero total guard).
- **Process Aggregation**: Verify `exclude_threads_from_toplist = true` merges same-name process CPU/MEM sums accurately and sorting matches `(cpu * 100 + mem)` default plus all 8 modal sort columns (ascending/descending/default).
- **Network Privacy Gate**: Assert zero outbound TCP/HTTPS packets are attempted when `PrivacyConfig` disables external IP, ping, and update checks.

### `zerta-filesystem`
- **Sorting & Special Entries**: Verify ordering (`Show disks`, `Go up` [omitted at `/`], directories, symlinks, files, other) and alphabetical tie-breaking.
- **Icon Matcher Parity**: Verify compiled Rust matcher matches expected icons across a representative corpus of filenames (`.rs`, `.js`, `.py`, `.md`, `.pdf`, `.png`, `.mp3`, `.mp4`, `Cargo.toml`, `Dockerfile`, `.git`, ZERTA config/theme/keyboard special files) and measure lookup latency (< 5 µs/file vs JS's 2,415 regex loop).
- **Mount Usage Math**: Assert `used / total * 100` clamps `[0, 100]` and handles `total == 0` safely (fixing upstream inverted math bug).
- **Watcher Debounce**: Create/rename/delete files in tempdir and verify `DirSnapshot` updates without refreshing on pure file content modification.

### `zerta-keyboard`
- **All 19 Layouts Validation**: Parse every layout JSON/TOML (including repaired `en-WORKMAN`) and confirm valid row counts, control sequence expansion (`~~~CTRLSEQ1..21~~~`), and arrow icons.
- **Dead-Key Finite State Machine**: Unit tests covering every character mapping across all 13 dead-key modes (including confirming **Cedilla resets to inactive after one character**, fixing the upstream stuck-on bug!).
- **Modifier Layers & Password Mode**: Verify Shift, CapsLock, Ctrl, Alt, AltGr, Fn priority rules, shortcut dispatch (`Ctrl+Shift+C`, `TAB_1..5`, custom shell shortcuts), and Password Mode suppressing visual active state + audio events.

### `zerta-ui`
- **Layout Solver Tests**: Verify zero overlapping panels and exact `vh`/`vw` ratios across 1920×1080 (16:9), 1920×1200 (16:10), 2560×1080 (21:9), 1280×1024 (5:4), 1024×768 (4:3), and 960×540 windowed mode across all 6 `LayoutPreset`s.
- **Augmented-UI Polygon Geometry**: Assert chamfer vertices stay well-formed even on very small rectangles.

---

## 3. Security Verification Checklist (Mandatory Phase 8 Gate)

1. **Zero Listening Sockets Check**: While running `zerta` with all 5 terminal tabs open, inspect `ss -tulpn` / `/proc/<pid>/fd` to confirm **0 listening TCP/UDP sockets** owned by `zerta`.
2. **Adversarial Directory Test**: Open a test directory containing hostile filenames (`$(touch /tmp/pwn)`, `` `id` ``, `a";echo PWN;#`, `a'b'c`, `<script>alert(1)</script>.txt`, circular symlink, 25 MB text file, FIFO pipe) and click / Shift+click / FuzzyFind every entry — verify zero command injection, zero crash, zero hang.
3. **Hostile Terminal Stream Test**: Run `cat` on binary fuzz/malicious OSC/CSI streams and confirm `alacritty_terminal` stays responsive with bounded memory.
4. **Dependency Vulnerability Audit**: `cargo audit` reports zero unmitigated advisories; `cargo deny check` passes license and source policies.
5. **Unsafe Code Audit**: Verify `#![forbid(unsafe_code)]` across workspace crates.

---

## 4. Visual Parity Verification Protocol

At Phases 4, 6, 7, and 8:
1. Capture full-resolution `1920×1080` screenshots of ZERTA running:
   - Default `tron` theme with `neofetch` + QWERTY keyboard (compare side-by-side with `edex-ui-reference/media/screenshot_default.png`).
   - `blade` theme with filesystem list view + TUI file manager (compare with `screenshot_blade.png`).
   - `tron-disrupted` theme with `cmatrix` + DVORAK keyboard (compare with `screenshot_disrupted.png`).
   - `nord` / `cyborg-focus` theme with `Show disks` view + `nvim` (compare with `screenshot_horizon.png`).
   - Boot sequence & `ZERTA` glitch title screen capture.
2. Inspect every region against `UI_SPECIFICATION.md`: grid spacing, panel margins, chamfered corner angles, skewed `35°` tabs, clock/sysinfo/CPU/RAM/toplist alignment, 3D globe fog & satellites, mirrored network graph symmetry, filesystem icons & spacebar, keyboard split-Enter & legends.

---

## 5. Performance & Resource Benchmarking Plan

Benchmarks are executed directly on a constrained Linux x86_64 Wayland reference laptop (dual-core mobile CPU, 4 GiB RAM class) and recorded verbatim in `benchmarks/RESULTS.md`:

| Benchmark | Method | Target |
|---|---|---|
| **Cold Startup (`--nointro`)** | Timestamp from `main()` entry to first completed `eframe::App::update` swap | `< 500 ms` |
| **Idle RSS / PSS RAM** | `smem` / `/proc/<pid>/smaps_rollup` after 60s idle with 1 shell tab | `50 – 150 MB` |
| **Active RSS / PSS RAM** | 5 active tabs (`htop`, `cmatrix`, `nvim`, `bash`×2) + Active Processes modal + FS viewer | `150 – 350 MB` |
| **Frame Time & FPS** | Internal frame-time histogram (p50 / p95 / p99 ms) during globe rotation + live charts + `cmatrix` | `60 FPS` (`p95 <= 16.7 ms`) |
| **Idle CPU Utilization** | `/proc/<pid>/stat` utime+stime delta over 60s idle | `< 5%` of 1 core |
| **Microbenchmarks (Criterion)** | `icon_match` (1,000 files), `terminal_parse_1mb_ansi`, `ram_440_update`, `color_filter_16` | Tracked for regression |
