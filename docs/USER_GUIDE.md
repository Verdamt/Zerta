# ZERTA — User & Administrator Guide (v0.1.0)

**ZERTA** is an independent, Rust-native, security-hardened sci-fi desktop terminal emulator, real-time system and network monitor with a 3D WGSL World View globe, CWD-synchronized filesystem browser with built-in viewers, and 19-layout virtual keyboard.

---

## 1. Installation (Linux x86_64)

### Option A — Debian / Ubuntu / Linux Mint (`.deb`)
Download `zerta_0.1.0_amd64.deb` from [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest) (or build locally into `dist/`), then install:
```bash
sudo apt install ./zerta_0.1.0_amd64.deb
```
Uninstall:
```bash
sudo apt remove zerta
```

### Option B — Portable Tarball (`.tar.gz`, no `sudo` required)
Download `zerta-0.1.0-linux-x86_64.tar.gz` from [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest):
```bash
tar -xzf zerta-0.1.0-linux-x86_64.tar.gz
cd zerta-0.1.0-linux-x86_64
./install.sh          # Installs to ~/.local (override with PREFIX=/custom/path)
```
Uninstall:
```bash
./uninstall.sh
```
Ensure `~/.local/bin` is in your `$PATH`.

### Option C — AppImage / Portable `AppDir`
If you have `dist/zerta-0.1.0-x86_64.AppImage`:
```bash
chmod +x zerta-0.1.0-x86_64.AppImage
./zerta-0.1.0-x86_64.AppImage
```
Or run directly from `dist/ZERTA.AppDir/AppRun`, or wrap `ZERTA.AppDir` with `appimagetool`:
```bash
ARCH=x86_64 appimagetool dist/ZERTA.AppDir dist/zerta-0.1.0-x86_64.AppImage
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
| `--windowed` | Launch in windowed mode instead of fullscreen (`F11` toggles fullscreen) |
| `--nointro` | Skip the 85-line ZERTA boot log and title glitch sequence |
| `--nocursor` | Hide the mouse cursor inside the ZERTA HUD |
| `--theme <NAME>` | Override active theme for this session (e.g., `--theme blade`, `--theme nord`) |
| `--renderer <BACKEND>` | Override `wgpu` backend: `auto` (default), `vulkan`, or `opengl` |
| `--config-dir <PATH>` | Override configuration/data directory (useful for isolated profiles) |
| `--check-config` | Headlessly validate config, theme, 14 shortcuts, and SQLite state, then exit |
| `--print-privacy-report` | Print active network privacy & outbound activity report and exit |
| `--version` / `--help` | Print version or usage summary |

### Performance Tip for Older Intel GPUs (Haswell / HD 4400)
On Intel Haswell GPUs where Mesa Vulkan support is incomplete, `--renderer auto` probes Vulkan and `llvmpipe` before falling back to OpenGL. Pass `--renderer opengl` (or set `renderer = "opengl"` in `~/.config/zerta/config.toml`) for instant OpenGL startup.

---

## 3. Configuration & Privacy-First Controls

Configuration and state files follow XDG directories:
- **Main config:** `~/.config/zerta/config.toml`
- **Shortcuts:** `~/.config/zerta/shortcuts.toml`
- **Custom themes:** `~/.config/zerta/themes/` (`.toml` or imported `.json`)
- **Custom keyboard layouts:** `~/.config/zerta/keyboards/` (`.json`)
- **Custom fonts:** `~/.config/zerta/fonts/` (`.ttf` / `.otf`, validated with 16 MiB cap)
- **Persistent window/version state:** `~/.local/share/zerta/state.db` (SQLite)

### Strict Offline-First Privacy Policy
By default, ZERTA makes **zero outbound network requests** and opens **zero listening sockets**:
- `allow_ping_probe = false` (opt-in TCP latency probe in `Netstat`)
- `allow_external_ip_lookup = false` (opt-in HTTPS public IPv4 lookup via `rustls`)
- `allow_update_check = false` (no unsolicited GitHub polling)
- `geoip_db_path = None` (loads only a user-supplied local `.mmdb` file — never auto-downloads GeoIP databases)

Press **`Ctrl+Shift+S`** to inspect or toggle privacy settings transparently at any time, or run `zerta --print-privacy-report`.

---

## 4. Themes, Layout Presets & Custom Typography

ZERTA ships **21 built-in themes** and **6 declarative layout presets** (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`):
- `tron`, `tron-notype`, `tron-disrupted`, `tron-fulltype`, `tron-typeleft`, `tron-colorfilter`
- `blade`, `nord`, `matrix`, `red`, `apollo`, `apollo-notype`, `interstellar`
- `chalkboard`, `chalkboard-notype`, `chalkboard-ligatures`
- `cyborg`, `cyborg-focus`, `navy`, `navy-notype`, `navy-disrupted`

**Live Hot-Switch:** Press **`Ctrl+Shift+T`** to switch themes or layout presets instantaneously without restarting your active shells — or click any `.toml` theme directly inside `~/.config/zerta/themes/` in the Filesystem panel.

**Default SIL OFL-1.1 Fonts:** UI uses **Saira Medium / Light**, terminal uses **Fira Mono** (or **Fira Code** for ligatures). Proprietary *United Sans* fonts are never bundled; users with their own licensed fonts may drop `.ttf`/`.otf` files into `~/.config/zerta/fonts/`.

---

## 5. Virtual Keyboard & Dead Keys

ZERTA includes **19 built-in multi-language keyboard layouts**:
`da-DK`, `de-DE`, `en-COLEMAK`, `en-DVORAK`, `en-GB`, `en-NORMAN`, `en-US`, `en-WORKMAN`, `es-ES`, `es-LAT`, `fr-BEPO`, `fr-FR`, `hu-HU`, `it-IT`, `nl-BE`, `pt-BR`, `sv-SE`, `tr-TR-F`, `tr-TR-Q`.

- **Physical mirroring:** Typing on a physical keyboard lights up matching keys (`active` + 100ms `blink`).
- **Hold-to-repeat:** Pressing and holding on-screen keys repeats after 400ms at 70ms cadence.
- **13 Dead-key modes + Greek:** Circumflex, Trema, Acute, Grave, Caron, Bar, Breve, Tilde, Macron, Cedilla (single-use), Overring, Greek, and Iota-subscript.
- **Password Mode (`Ctrl+Shift+P`):** Dims the keyboard to 50%, hides the pointer over the keyboard, and suppresses visual key highlights and keystroke audio cues.

---

## 6. Interactive Hotkeys (Default 14 Shortcuts)

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+C` / `Ctrl+Shift+V` (or `Shift+Insert`) | Copy terminal selection / Safe bracketed paste (`Ctrl+C`/`X`/`V` pass directly to the PTY) |
| `Ctrl+1` .. `Ctrl+5`, `Ctrl+Tab`, `Ctrl+Shift+Tab` | Focus or spawn terminal tabs (`EMPTY` → `#N - <proc>`) |
| `Shift+PageUp` / `Shift+PageDown` (or wheel) | Scroll 1,500-line terminal scrollback buffer |
| `Ctrl+Shift+F` | Open `FuzzyFinder` modal (POSIX-quoted path insertion) |
| `Ctrl+Shift+L` / `Ctrl+Shift+H` | Toggle Filesystem List/Grid view / Toggle dotfiles visibility |
| `Ctrl+Shift+P` | Toggle Virtual Keyboard Password Mode |
| `Ctrl+Shift+T` | Open Theme & Layout Switcher modal |
| `Ctrl+Shift+S` | Open Settings / Network Privacy & Activity modal |
| `Ctrl+Shift+K` | Open Shortcuts modal |
| `F11` | Toggle Fullscreen / Windowed mode |

---

## 7. Filesystem Panel & Safe Built-In Viewers

- **Click directory:** Sends POSIX-quoted `cd -- '<path>'` to the active terminal (safe against `$()`, backticks, quotes, and leading `-`).
- **`Shift+Click`:** Inserts POSIX-quoted path into the active terminal.
- **`Ctrl+Click`:** Opens non-executable files in the system default application (`xdg-open`; executable scripts, `.desktop` files, and FIFOs are blocked for safety).
- **Click supported file:** Opens native built-in modal viewer:
  - **Text Editor:** UTF-8 files up to 10 MiB, binary-checked, atomic saves.
  - **Image Viewer:** PNG, JPEG, GIF, WebP, BMP, ICO, and SVG (`resvg`).
  - **PDF Reader:** Pure-Rust `hayro` renderer (50%–200% zoom, page navigation).
  - **Media Player:** Native audio playback when built with `--features audio`; video shows metadata preview with safe external launcher.
- **Click `Show disks`:** Displays mounted block devices (`EXIT DISPLAY` returns to CWD).

---

## 8. Troubleshooting

- **Audio silent:** Check that ZERTA was built with `--features audio` (`zerta --check-config` prints `audio_feature=true`), `audio = true` in `config.toml`, and `Password Mode` (`Ctrl+Shift+P`) is off.
- **Slow startup on Intel Haswell:** Run `zerta --renderer opengl` or set `renderer = "opengl"` in `~/.config/zerta/config.toml`.
- **Single-instance lock error:** Only one ZERTA instance runs per config directory; pass `--config-dir /tmp/zerta-alt` to launch an isolated second instance.
