# ZERTA — User & Administrator Guide (v0.1.11)

**ZERTA** is an independent, Rust-native, offline-first security cockpit terminal with the VERDAMT Obsidian HUD, collapsible Inspector Rail (`SYS | GLOBE | FILES | RADAR`), on-demand 3D WGSL globe, CWD-synchronized filesystem browser with safe viewers, and terminal-safe Command Palette.

---

## 1. Installation (Linux x86_64)

See [`docs/INSTALL.md`](INSTALL.md) for the complete per-distro installation guide (Debian/Ubuntu/Mint, Arch Linux AUR `zerta-bin` / `zerta-git`, Fedora/openSUSE, SHA-256 verification, and runtime packages).

### Option A — Debian / Ubuntu / Linux Mint (`.deb`)
Download `zerta_<VERSION>_amd64.deb` from [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest) (or build locally into `dist/`), then install:
```bash
sudo apt install ./zerta_<VERSION>_amd64.deb
```
Uninstall:
```bash
sudo apt remove zerta
```

### Option B — Portable Tarball (`.tar.gz`, no `sudo` required)
Download `zerta-<VERSION>-linux-x86_64.tar.gz` from [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest):
```bash
tar -xzf zerta-<VERSION>-linux-x86_64.tar.gz
cd zerta-<VERSION>-linux-x86_64
./install.sh          # Installs to ~/.local (override with PREFIX=/custom/path)
```
Uninstall:
```bash
./uninstall.sh
```
Ensure `~/.local/bin` is in your `$PATH`.

### Option C — AppImage / Portable `AppDir`
If you have `dist/zerta-<VERSION>-x86_64.AppImage`:
```bash
chmod +x zerta-<VERSION>-x86_64.AppImage
./zerta-<VERSION>-x86_64.AppImage
```
Or run directly from `dist/ZERTA.AppDir/AppRun`, or wrap `ZERTA.AppDir` with `appimagetool`:
```bash
ARCH=x86_64 appimagetool dist/ZERTA.AppDir dist/zerta-<VERSION>-x86_64.AppImage
```

### Option D — Building From Source
Requirements: Rust `>= 1.95`, standard C linker toolchain; optional `libasound2-dev` for native ALSA audio SFX (`--features audio`).
```bash
git clone https://github.com/Verdamt/Zerta.git
cd Zerta

# Default build (offline-first, zero extra library dependencies)
cargo build --release --bin zerta

# With native ALSA sound effects (13 embedded WAV cues)
cargo build --release --features audio --bin zerta

# Low-RAM workstation build (e.g., 4 GiB RAM / HDD):
cargo build --release --features audio \
  --config 'profile.release.lto=false' \
  --config 'profile.release.codegen-units=16' \
  -j 1 --bin zerta

# Install local user symlink, icons, and desktop entry (~/.local):
./scripts/install-local-desktop.sh
```

---

## 2. Launching & CLI Reference

```bash
zerta [OPTIONS]
```

| Flag | Description |
|---|---|
| `--windowed` | Force windowed mode even if config or saved state requests fullscreen (since `v0.1.10`, fresh installs already launch in a resizable desktop window with native OS titlebar; bare `F11` and Top Bar `FS`/`WIN` toggle fullscreen) |
| `--nointro` | Skip the sub-second (`< 0.9s`) VERDAMT Obsidian emblem calibration intro |
| `--nocursor` | Hide the mouse cursor inside the ZERTA HUD |
| `--theme <NAME>` | Override active theme for this session (e.g., `--theme nord-slate`, `--theme crimson-watch`) |
| `--renderer <BACKEND>` | Override `wgpu` backend: `auto` (default), `vulkan`, or `opengl` |
| `--config-dir <PATH>` | Override configuration/data directory (useful for isolated profiles) |
| `--check-config` | Headlessly validate config, theme, 17 shortcuts, and SQLite state, then exit |
| `--print-privacy-report` | Print active network privacy & outbound activity report and exit |
| `--version` / `--help` | Print version or usage summary |

### Fast GPU Auto-Selection (`--renderer auto`)
Starting in `v0.1.5`, `--renderer auto` runs a sub-millisecond (`< 1 ms`) Linux DRM PCI & Vulkan ICD pre-probe and caches the resolved auto backend in `~/.local/share/zerta/state.db` keyed by GPU + kernel fingerprint. Older integrated GPUs and hosts without hardware Vulkan ICDs skip Vulkan/`llvmpipe` probing automatically and jump straight to OpenGL. Explicit `--renderer opengl` or `--renderer vulkan` flags (or `renderer = "opengl"` / `"vulkan"` in `~/.config/zerta/config.toml`) always override auto-detection.

### Window Management & Terminal Fidelity (`v0.1.10`–`v0.1.11`)
- **Windowed-first desktop defaults:** Fresh installs open as a normal resizable window with native OS decorations (`force_fullscreen = false`, `allow_windowed = true`). Bare **`F11`** (never `Shift+F11` / `Ctrl+F11`, which pass cleanly to the PTY), the Top Tactical Bar **`FS`/`WIN`** and **`_`** (Minimize) pills, and the `Ctrl+Shift+P` Command Palette control fullscreen/windowed and minimize states cleanly on Wayland and X11.
- **Modern TUI & AI CLI compatibility:** Deferred lock-safe PTY replies answer live **OSC 4/10/11/12** theme palette queries, **CSI 14t** pixel geometry queries, and **DECSET 1004** focus notifications, alongside wavy **`undercurl`** rendering, shifted `Alt`/`Ctrl` punctuation, and modal-isolated shortcuts.
- **Selective telemetry overhead:** Linux `/proc/<pid>/smaps_rollup` PSS probing runs only when the `SYS` rail tab or `Active Processes` modal is visible (0 scans when hidden or in `Zen` mode), network peer scans & repaints gate to visible network panels, and the 3D WGSL Globe pauses GPU redraws off-tab.

---

## 3. Configuration & Privacy-First Controls

Configuration and state files follow XDG directories:
- **Main config:** `~/.config/zerta/config.toml`
- **Shortcuts:** `~/.config/zerta/shortcuts.toml`
- **Custom themes:** `~/.config/zerta/themes/` (`.toml` or imported `.json`)
- **Custom fonts:** `~/.config/zerta/fonts/` (`.ttf` / `.otf`, TOCTOU-bounded with 16 MiB cap)
- **Persistent window/version state:** `~/.local/share/zerta/state.db` (SQLite)

### Strict Offline-First Privacy Policy
By default, ZERTA makes **zero outbound network requests** and opens **zero listening network ports (TCP/UDP)**:
- `allow_ping_probe = false` (opt-in TCP latency probe in `Netstat`)
- `allow_external_ip_lookup = false` (opt-in HTTPS public IPv4 lookup via `rustls`)
- `allow_update_check = false` (no unsolicited GitHub polling)
- `geoip_db_path = None` (loads only a user-supplied local `.mmdb` file — never auto-downloads GeoIP databases)

Press **`Ctrl+Shift+S`** to inspect or toggle privacy settings transparently at any time, or run `zerta --print-privacy-report`.

---

## 4. Themes, Layout Presets & Custom Typography

ZERTA ships **5 curated themes** and **2 declarative layout presets** (`Command`, `Zen`):
- `verdamt-obsidian` (default), `nord-slate`, `midnight-amber`, `stealth-mono`, `crimson-watch`

Legacy configs referencing removed theme or layout names automatically fall back cleanly to `verdamt-obsidian` / `Command`.

**Live Hot-Switch:** Press **`Ctrl+Shift+T`** (or open the Command Palette via **`Ctrl+Shift+P`**) to switch themes or layouts instantaneously without restarting active shells — or click any `.toml` theme directly inside `~/.config/zerta/themes/` in the Filesystem panel.

**Default SIL OFL-1.1 Fonts & Custom Overrides:** UI uses **Saira Medium / Light**, terminal uses **Fira Mono** (or **Fira Code**). Proprietary *United Sans* fonts are never bundled; users with their own licensed fonts may drop `.ttf`/`.otf` files into `~/.config/zerta/fonts/`. Custom family resolution supports suffix-tolerant file stems (for example, `"JetBrains Mono"` resolves `JetBrainsMono-Regular.ttf`), and you can set `term_font_family` in `config.toml` or pick a terminal font live inside **Settings (`Ctrl+Shift+S`)**.

---

## 5. Interactive Hotkeys (Default 17 Shortcuts)

Existing `shortcuts.toml` files from older releases are migrated conflict-safely on load: missing defaults are appended automatically, while any existing user binding on a conflicting trigger is preserved with a warning.

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+P` | Open Command Palette (terminal-safe; `Ctrl+K`/`Ctrl+B` pass to shell) |
| `Ctrl+Shift+B` | Toggle collapsible Inspector Rail (`SYS \| GLOBE \| FILES \| RADAR`) |
| `Ctrl+Shift+Z` | Toggle `Zen` 100% full-width terminal mode |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` (or `Shift+Insert`) | Copy terminal selection / Safe bracketed paste (`Ctrl+C`/`X`/`V` pass directly to the PTY) |
| `Ctrl+1` .. `Ctrl+5`, `Ctrl+Tab`, `Ctrl+Shift+Tab` | Focus or spawn terminal tabs (`EMPTY` → `#N - <proc>`) |
| `Shift+PageUp` / `Shift+PageDown` (or wheel) | Scroll 1,500-line terminal scrollback buffer |
| `Ctrl+Shift+F` | Open `FuzzyFinder` modal (quoted path insertion) |
| `Ctrl+Shift+L` / `Ctrl+Shift+H` | Toggle Filesystem List/Grid view / Toggle dotfiles visibility |
| `Ctrl+Shift+M` | Toggle Password Audio Mask Mode (mutes terminal SFX) |
| `Ctrl+Shift+T` | Open Theme & Layout Switcher modal |
| `Ctrl+Shift+S` | Open Settings / Network Privacy & Activity modal |
| `Ctrl+Shift+K` | Open Shortcuts modal |
| `F11` (bare) | Toggle Fullscreen / Windowed mode (also via Top Bar `FS`/`WIN` & `_` Minimize pills; modified `F11` chords pass to the PTY) |

---

## 6. Filesystem Panel & Safe Built-In Viewers

- **Click directory:** Sends shell-quoted `cd -- '<path>'` to the active terminal only when a supported shell is in the foreground and the cursor line appears cleanly at an empty prompt (fail-closed: if half-typed input or an uncertain prompt is detected, opens detached in the explorer with a notice instead of executing partial input).
- **`Shift+Click`:** Inserts shell-quoted path into the active terminal.
- **`Ctrl+Click`:** Opens non-executable files in the system default application (`xdg-open`; executable scripts, `.desktop` files, and FIFOs are blocked for safety).
- **Click supported file:** Opens native built-in modal viewer:
  - **Text Editor:** UTF-8 files up to 10 MiB, binary-checked, atomic saves, and unsaved-change confirmation (`SAVE & CLOSE` / `DISCARD` / `CANCEL`) before closing dirty buffers.
  - **Image Viewer:** TOCTOU-bounded PNG, JPEG, GIF, WebP, BMP, ICO (`64 MiB` decode cap), and SVG (`resvg`, `2 MiB` cap).
  - **PDF Reader:** TOCTOU-bounded pure-Rust `hayro` renderer (50%–200% zoom, page navigation).
  - **Media Player:** Native streaming audio playback when built with `--features audio`; video shows metadata preview with safe external launcher.
- **Click `Show disks`:** Displays mounted block devices (`EXIT DISPLAY` returns to CWD).

---

## 7. Troubleshooting

- **Audio silent:** Check that ZERTA was built with `--features audio` (`zerta --check-config` prints `audio_feature=true`), `audio = true` in `config.toml`, and `Password Audio Mask Mode` (`Ctrl+Shift+M`) is off.
- **Missing `libxkbcommon-x11.so` on X11:** Install `libxkbcommon-x11-0` (Debian/Ubuntu/Mint) or `libxkbcommon-x11` (Fedora/Arch), or run under Wayland.
- **Slow startup on older integrated GPUs:** Run `zerta --renderer opengl` or set `renderer = "opengl"` in `~/.config/zerta/config.toml`.
- **Single-instance lock error:** Only one ZERTA instance runs per config directory; pass `--config-dir /tmp/zerta-alt` to launch an isolated second instance.
- **Non-fatal persistence / migration warnings:** Starting in `v0.1.7`, SQLite state save errors, legacy theme fallbacks, and shortcut conflict warnings appear directly in the bottom status strip (or as a floating pill in `Zen` mode) — hover to read the full redacted message or click `[×]` to dismiss.
