# Installing ZERTA (Linux x86_64)

This guide covers all supported Linux x86_64 installation methods, runtime dependencies per distribution, SHA-256 verification, and common display/audio troubleshooting.

> **Platform scope (`0.1.x`):** ZERTA currently targets **Linux x86_64** (Wayland & X11). Pre-built releases ship as `.deb`, `.AppImage`, and portable `.tar.gz` alongside `SHA256SUMS.txt`, plus upstream Arch Linux AUR `PKGBUILD` templates (`zerta-bin`, `zerta-git`). Fedora COPR and Debian/Ubuntu PPA repositories are intentionally deferred during solo-maintained `0.1.x` stabilization.

---

## 1. Verify Release Checksums (Recommended)

Every GitHub Release at [github.com/Verdamt/Zerta/releases/latest](https://github.com/Verdamt/Zerta/releases/latest) includes `SHA256SUMS.txt`. Always verify downloaded artifacts before installing:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
```

---

## 2. Debian / Ubuntu / Linux Mint (`.deb`)

Download `zerta_<VERSION>_amd64.deb` from GitHub Releases, then install with `apt` so dependencies are resolved automatically:

```bash
sudo apt install ./zerta_<VERSION>_amd64.deb
```

### Runtime Dependencies
- **Automatic (`Depends`):** `libc6`, `libgcc-s1`, and `libasound2t64 | libasound2` (when built with `--features audio`).
- **Recommended (`Recommends`):** `libwayland-client0`, `libx11-6`, `libxkbcommon0`, `libxkbcommon-x11-0`, `libgl1`, `libvulkan1`, `xdg-utils`.
- If launching on **X11** in a minimal environment and XKB is missing:
  ```bash
  sudo apt install libxkbcommon-x11-0
  ```

### Uninstall
```bash
sudo apt remove zerta
```

---

## 3. Arch Linux / Manjaro / EndeavourOS (AUR Templates)

Upstream Arch `PKGBUILD` templates live in [`packaging/aur/`](../packaging/aur/README.md):

- **`zerta-bin`** — installs the pre-built GitHub Release tarball (`zerta-<VERSION>-linux-x86_64.tar.gz`) with native ALSA SFX.
- **`zerta-git`** — builds directly from `git+https://github.com/Verdamt/Zerta.git` (`main`).

### Build & Install Locally with `makepkg`
```bash
# Source build from git main:
git clone https://github.com/Verdamt/Zerta.git
cd Zerta/packaging/aur/zerta-git
makepkg -si
```

### Arch Runtime Packages
- Core: `glibc`, `gcc-libs`, `alsa-lib`, `hicolor-icon-theme`
- X11 sessions: `sudo pacman -S libxkbcommon-x11`
- Wayland / GPU / external opener: `wayland`, `mesa`, `vulkan-icd-loader`, `xdg-utils`

---

## 4. Fedora / openSUSE / Other Linux Distros

Use either the **AppImage** or the **portable `.tar.gz` archive** from GitHub Releases.

### Option A — AppImage (`zerta-<VERSION>-x86_64.AppImage`)
```bash
chmod +x zerta-<VERSION>-x86_64.AppImage
./zerta-<VERSION>-x86_64.AppImage
```
If FUSE2 (`libfuse2`) is not installed on your distro, run with extract-and-run:
```bash
./zerta-<VERSION>-x86_64.AppImage --appimage-extract-and-run
```

### Option B — Portable Tarball (no `sudo` required)
```bash
tar -xzf zerta-<VERSION>-linux-x86_64.tar.gz
cd zerta-<VERSION>-linux-x86_64
./install.sh            # Installs into ~/.local (override with PREFIX=/custom/path)
```
Make sure `~/.local/bin` is in your `$PATH`. Remove later with `./uninstall.sh` (preserves `~/.config/zerta/`).

### Distro Runtime Packages (X11 / Audio)
- **Fedora / RHEL-family:**
  ```bash
  sudo dnf install libxkbcommon-x11 alsa-lib mesa-dri-drivers xdg-utils
  ```
- **openSUSE:**
  ```bash
  sudo zypper install libxkbcommon-x11-0 libasound2 Mesa-dri xdg-utils
  ```

---

## 5. Building From Source

### Prerequisites
- **Rust toolchain:** `>= 1.95` (`rustup`, `cargo`)
- **C linker toolchain:** `gcc` / `clang` + linker (`ld` or `lld`)
- **Optional native ALSA audio SFX (`--features audio`):**
  - Debian/Ubuntu: `sudo apt install libasound2-dev pkg-config`
  - Fedora: `sudo dnf install alsa-lib-devel pkgconf-pkg-config`
  - Arch: `sudo pacman -S alsa-lib pkgconf`

### Compile & Install Desktop Entry
```bash
git clone https://github.com/Verdamt/Zerta.git
cd Zerta

# Build with native ALSA sound effects (13 embedded WAV cues)
cargo build --release --features audio --bin zerta

# Or zero-extra-dependency build (silent fallback, no libasound2-dev needed)
cargo build --release --bin zerta

# Install user symlink, Hicolor icons (16..512px), and .desktop launcher into ~/.local:
./scripts/install-local-desktop.sh
```

### Low-RAM Workstation Build Recipe (4 GiB RAM / HDD)
If full Thin LTO exhausts RAM on constrained machines:
```bash
cargo build --release --features audio \
  --config 'profile.release.lto=false' \
  --config 'profile.release.codegen-units=16' \
  -j 1 --bin zerta
```

### Build Local Linux Release Bundles (`.deb`, `.tar.gz`, `AppDir`, `SHA256SUMS.txt`)
```bash
./packaging/build-release.sh
```

---

## 6. Post-Install Verification

Run these headless checks after installing:

```bash
zerta --version
zerta --check-config
zerta --print-privacy-report
```

Expected highlights:
- `zerta --check-config` confirms config/theme/shortcuts validity, `audio_feature=true|false`, and SQLite `state.db` readiness.
- `zerta --print-privacy-report` confirms strict offline-first defaults (`allow_ping_probe = false`, `allow_external_ip_lookup = false`, `allow_update_check = false`, zero listening network ports).

---

## 7. Quick Troubleshooting

| Symptom | Fix |
|---|---|
| Missing `libxkbcommon-x11.so` under X11 | Install `libxkbcommon-x11-0` (Debian/Ubuntu), `libxkbcommon-x11` (Arch/Fedora), or launch under Wayland. |
| Wayland init error | Verify Wayland runtime libs or retry with `WINIT_UNIX_BACKEND=x11 zerta`. |
| GPU adapter issue | `--renderer auto` runs a `< 1 ms` Linux DRM/Vulkan pre-probe and caches the auto backend in `state.db`. Force explicitly with `zerta --renderer opengl` or `zerta --renderer vulkan`. |
| No UI sound effects | Check `audio_feature=true` in `zerta --check-config`, `audio = true` in `~/.config/zerta/config.toml`, and ensure Password Audio Mask Mode (`Ctrl+Shift+M`) is off. |
| Single-instance lock active | Only one ZERTA instance runs per config directory; use `zerta --config-dir /tmp/zerta-alt` for an isolated second window. |
