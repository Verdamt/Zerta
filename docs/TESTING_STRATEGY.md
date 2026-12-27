# ZERTA — Testing, Verification & Benchmarking Strategy

**Document Status:** Updated for `v0.1.11` (9 Workspace Crates · **149 / 149** Passing Workspace Tests + 12 `--features audio` + 1M-Iteration CI ANSI Fuzzing)  
**Core Rule:** Never claim verification without running the actual checks; never fabricate benchmark numbers; report exact verified scope honestly.

---

## 1. Testing Pyramid & Automation Scope

| Layer | Scope | Execution Environment | Trigger |
|---|---|---|---|
| **Static Analysis & Policy** | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo audit`, `cargo deny check` | Local & CI (`.github/workflows/ci.yml`) | Every PR / release |
| **Unit & Property Tests** | Pure domain logic across all 8 library crates + `zerta-app` (zero display server required) | Headless Linux | Every code change |
| **Integration Tests** | Domain suites under `crates/app/tests/`: `foundation_integration`, `terminal_lifecycle`, `monitoring_integration`, `filesystem_integration` | Headless Linux | Every PR / release |
| **Security Adversarial & Fuzz Tests** | `crates/app/tests/security_policy.rs` + deterministic `ansi_fuzz` (`5,000`-iter smoke in `cargo test`; `1,000,000`-iter CI workflow `.github/workflows/fuzz.yml`) | Headless Linux | Every security/FS/terminal edit & scheduled CI |
| **Packaging & Metadata Checks** | `bash -n packaging/*.sh scripts/*.sh packaging/aur/*/PKGBUILD`, `desktop-file-validate`, `appstreamcli validate --no-net` | Local & CI | Every packaging/release change |
| **Performance Benchmarks** | Deterministic microbenchmarks & headless `egui` frame-pacing (`crates/app/examples/phase8_bench.rs`) + live RSS/PSS/startup measurements | Reference Linux workstation | Render/perf baselines (`benchmarks/RESULTS.md`) |

---

## 2. Crate-by-Crate Test Coverage (`9` Crates)

### `zerta-core`
- **ANSI Color Filter Math:** Golden vectors verifying all 12 `ColorFilterOp` ops (`grayscale`, `mix`, `rotate`, `saturate`, `lighten`, `darken`, etc.).
- **RingSeries:** Wrap-around indexing, min/max tracking, zero allocations on push.
- **StateDb (SQLite):** Schema migration, window state persistence (windowed-first default since `v0.1.10`), GPU auto-backend cache, and version history.
- **Audio Service (`--features audio`):** 12 audio-feature unit tests covering 13 embedded WAV cues, stdout throttling, and Password Audio Mask suppression.

### `zerta-configuration`
- **5 Curated Themes & Legacy Fallbacks:** Parse validation, WCAG AAA (`>= 7.0:1`) foreground contrast checks, dark-surface assertions, `load_theme_with_fallback` for removed legacy theme names, and safe legacy `.json` CSS stripping.
- **17 Default Shortcuts & Conflict-Safe Migration:** UI-agnostic `parse_trigger` / `parse_trigger_key`, `load_or_create_with_migration()` (`BUG-5`), legacy `KB_PASSMODE` → `TOGGLE_PASSWORD_AUDIO_MASK` serde alias round-trip, and legacy `LayoutPreset` aliases.
- **Identifiers & Atomic Persistence:** `validate_safe_identifier` rejecting traversal/control/bidi chars, exclusive `0o600` atomic writes with Unix parent-dir `sync_all()`, and dead-PID orphan `.tmp.<pid>` cleanup.

### `zerta-security`
- **POSIX & `fish` Shell Quoting:** Byte-for-byte round-trip tests through real `/bin/sh` and `fish` across `$(...)`, backticks, quotes, `-rf`, Unicode, metacharacters, and rejection of `\n`/`\r`/`\0`/`ESC`, plus fail-closed `ShellDialect::Unsupported`.
- **TOCTOU File Open Guards:** `read_validated_bytes()` & `validate_open_file()` rejecting FIFOs, symlink cycles, oversized files, binary payloads, and executable/`.desktop` external-open attempts.
- **Best-Effort Secret Redaction:** `redact_text()` covering `Bearer`/`Basic`, JWT, PEM private keys, token prefixes (`ghp_`, `sk-`, `AKIA`, `xoxb-`), CLI flags, URL credentials, and fuzz-discovered ANSI-adjacent token edge cases.

### `zerta-terminal`
- **PTY Lifecycle & Fidelity:** 5 concurrent tabs, `TIOCSWINSZ` resize with cell pixel dimensions, 256-color/24-bit TrueColor, 1,500-line scrollback cap, lock-safe deferred `PtyWrite` replies, live OSC 4/10/11/12 color queries, CSI 14t, DECSET 1004 focus events, strict allowlist bracketed paste, fail-closed `is_safe_for_shell_cd` pending-input guard, direct Linux `/proc` CWD & `tpgid` tracking, and concurrent `rustix` process-group teardown (`close_all()`).

### `zerta-system-monitor` & `zerta-network-monitor`
- **Telemetry & Selective PSS:** Synthetic `/proc`/`/sys` fixtures, 440-dot RAM quantization summing strictly to `440`, thread-filtered process lists (`without_tasks()`), selective `/proc/<pid>/smaps_rollup` PSS parsing with `*` RSS fallback, and `spawn_blocking` actor tests.
- **Offline-First Network Privacy Gate:** Zero outbound packets when `PrivacyPolicy` defaults are active, `/proc/net/tcp*` `ESTABLISHED` peer parsing, IPv6/port `Host` header formatting, cached TLS root store, and `HEAD` release redirect host validation.

### `zerta-filesystem`
- **Directory Browser & Icon Matcher:** Sorting, `MAX_DIRECTORY_ENTRIES` (`10,000`) truncation metadata, 1,664-SVG `resvg` icon matcher (< 1 µs/file), mount usage clamping, and `notify` debounce ignoring pure data writes.
- **Hardened Built-In Viewers:** Text Editor atomic permission-preserving save + dirty close confirmation, Image/SVG decompression-bomb limits (`64 MiB` / `16384px` / `2 MiB` SVG), and `hayro` PDF page/dimension caps (`2,000` pages / `4096px`).

### `zerta-ui` & `zerta-app`
- **HUD & Layout Solver:** `Command` & `Zen` layouts across aspect ratios and rail states, fractional HiDPI pixel snapping, wavy `undercurl`, 3,937-tile 3D WGSL Globe mesh & contrast boost, sub-second `BootChoreography` check, HUD notice queue TTL, modal-isolated shortcuts, and embedded window icon decode.

*(Note: `zerta-keyboard` tests were retired when `crates/keyboard` was permanently removed in `v0.1.3`.)*

---

## 3. Mandatory Security Verification Gates

1. **Zero Listening Network Ports:** Verified in `crates/app/tests/security_policy.rs` (`/proc/net/{tcp,tcp6,udp,udp6}`) and live Wayland runs (`ss -tulnp` = `0` TCP / `0` UDP).
2. **Adversarial Directory & Input Suite:** Hostile filenames, circular symlinks, live Unix FIFOs (zero hang), oversized/binary files, executable/`.desktop` blocks, and hostile ANSI/OSC/CSI fuzz streams (`ansi_fuzz`).
3. **Supply Chain & Unsafe Policy:** `#![forbid(unsafe_code)]` verified across all 9 workspace crates; `cargo audit` (0 advisories) and `cargo deny check` passing cleanly.

---

## 4. Benchmarking & Visual Verification

- Measured microbenchmarks, headless `egui` layout/tessellation frame-pacing (`0.21 ms` terminal at `1.25×` HiDPI; `0.75 ms` full 1080p HUD p50), binary sizes, and live Wayland GUI RSS/PSS (`142.8 MiB RSS` / `137.5 MiB PSS` / `0 kB Swap`) are recorded in [`benchmarks/RESULTS.md`](../benchmarks/RESULTS.md).
- Original Phase 8 (`v0.1.0`) screenshot parity audit against the upstream reference is archived in [`docs/VISUAL_PARITY_REPORT.md`](VISUAL_PARITY_REPORT.md).
