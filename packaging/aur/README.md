# Arch Linux AUR Packaging (`zerta-bin` & `zerta-git`)

This directory holds the upstream-maintained Arch Linux `PKGBUILD` templates for ZERTA:

- [`zerta-bin/PKGBUILD`](zerta-bin/PKGBUILD) — installs the pre-built GitHub Release tarball (`zerta-<version>-linux-x86_64.tar.gz`) with native ALSA audio SFX support.
- [`zerta-git/PKGBUILD`](zerta-git/PKGBUILD) — compiles directly from `https://github.com/Verdamt/Zerta.git` (`main`) with `--frozen --release --features audio`.

> **Solo-maintainer scope:** AUR is the first community-distro package template added in `0.1.x`. Fedora COPR and Debian/Ubuntu PPA pipelines are intentionally deferred until public demand justifies maintaining additional distro repositories; Fedora and Debian/Ubuntu users are supported directly via the signed-checksum `.AppImage`, `.deb`, and portable `.tar.gz` release artifacts.

## Local Build & Test on Arch Linux

```bash
# Binary release package (requires the matching GitHub Release tarball to be published):
cd packaging/aur/zerta-bin
updpkgsums
makepkg --printsrcinfo > .SRCINFO
makepkg -si

# Or source build from git:
cd packaging/aur/zerta-git
makepkg --printsrcinfo > .SRCINFO
makepkg -si
```

## Release Sync Checklist (Before Pushing to AUR)

1. Confirm the GitHub Release tag (`vX.Y.Z`) and `SHA256SUMS.txt` are published.
2. Update `pkgver` in `zerta-bin/PKGBUILD` and set `sha256sums` to the exact SHA-256 of `zerta-X.Y.Z-linux-x86_64.tar.gz` (never publish `SKIP` for `zerta-bin` on AUR).
3. Regenerate `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`) and verify with `namcap PKGBUILD zerta-bin-*.pkg.tar.zst`.
