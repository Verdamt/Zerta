#!/usr/bin/env bash
set -euo pipefail
umask 022

# Build a Debian / Ubuntu / Linux Mint `.deb` package for ZERTA using standard `dpkg-deb`.
# Usage:
#   ./packaging/build-deb.sh [path/to/zerta-binary]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
VERSION="$(awk -F'"' '/^version = / {print $2; exit}' "${REPO_ROOT}/Cargo.toml")"
ARCH="amd64"
BIN_PATH="${1:-${REPO_ROOT}/target/release/zerta}"
DIST_DIR="${REPO_ROOT}/dist"
STAGE_DIR="$(mktemp -d "${TMPDIR:-/tmp}/zerta-deb.XXXXXX")"
OUT_DEB="${DIST_DIR}/zerta_${VERSION}_${ARCH}.deb"

cleanup() {
    rm -rf "${STAGE_DIR}"
}
trap cleanup EXIT

if [[ ! -x "${BIN_PATH}" ]]; then
    echo "Error: executable zerta binary not found at ${BIN_PATH}" >&2
    exit 1
fi

mkdir -p "${DIST_DIR}" \
    "${STAGE_DIR}/DEBIAN" \
    "${STAGE_DIR}/usr/bin" \
    "${STAGE_DIR}/usr/share/applications" \
    "${STAGE_DIR}/usr/share/metainfo" \
    "${STAGE_DIR}/usr/share/doc/zerta"

# 1. Binary
install -m 0755 "${BIN_PATH}" "${STAGE_DIR}/usr/bin/zerta"

# 2. Desktop entry & AppStream metadata
install -m 0644 "${SCRIPT_DIR}/zerta.desktop" "${STAGE_DIR}/usr/share/applications/zerta.desktop"
if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "${STAGE_DIR}/usr/share/applications/zerta.desktop"
fi
install -m 0644 "${SCRIPT_DIR}/io.github.verdamt.zerta.metainfo.xml" \
    "${STAGE_DIR}/usr/share/metainfo/io.github.verdamt.zerta.metainfo.xml"

# 3. Multi-resolution Hicolor PNG icons
for size in 16 24 32 48 64 128 256 512; do
    src_icon="${REPO_ROOT}/assets/icons/app/zerta-${size}.png"
    if [[ ! -f "${src_icon}" ]]; then
        echo "Error: missing icon ${src_icon}" >&2
        exit 1
    fi
    install -d "${STAGE_DIR}/usr/share/icons/hicolor/${size}x${size}/apps"
    install -m 0644 "${src_icon}" "${STAGE_DIR}/usr/share/icons/hicolor/${size}x${size}/apps/zerta.png"
done

# 4. Documentation & license notices
install -m 0644 "${REPO_ROOT}/README.md" "${STAGE_DIR}/usr/share/doc/zerta/README.md"
install -m 0644 "${REPO_ROOT}/CHANGELOG.md" "${STAGE_DIR}/usr/share/doc/zerta/CHANGELOG.md"
install -m 0644 "${REPO_ROOT}/THIRD_PARTY_NOTICES.md" "${STAGE_DIR}/usr/share/doc/zerta/THIRD_PARTY_NOTICES.md"
install -m 0644 "${REPO_ROOT}/LICENSE" "${STAGE_DIR}/usr/share/doc/zerta/copyright"
if [[ -f "${REPO_ROOT}/docs/USER_GUIDE.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/USER_GUIDE.md" "${STAGE_DIR}/usr/share/doc/zerta/USER_GUIDE.md"
fi
if [[ -f "${REPO_ROOT}/docs/INSTALL.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/INSTALL.md" "${STAGE_DIR}/usr/share/doc/zerta/INSTALL.md"
fi

# 5. Derive Debian runtime dependencies accurately from `ldd`
DEPENDS="libc6 (>= 2.34), libgcc-s1"
if ldd "${BIN_PATH}" 2>/dev/null | grep -q "libasound\.so"; then
    DEPENDS="${DEPENDS}, libasound2t64 | libasound2"
fi

INSTALLED_SIZE="$(du -sk "${STAGE_DIR}/usr" | awk '{print $1}')"

cat > "${STAGE_DIR}/DEBIAN/control" <<EOF
Package: zerta
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_SIZE}
Depends: ${DEPENDS}
Recommends: libwayland-client0, libx11-6, libxkbcommon0, libxkbcommon-x11-0, libgl1, libvulkan1, xdg-utils
Maintainer: Samasta (Verdamt) <verdamt@gmail.com>
Homepage: https://github.com/Verdamt/Zerta
Description: Offline-first Rust-native security cockpit terminal emulator
 ZERTA is an independent, security-hardened, Rust-native desktop terminal
 emulator featuring the VERDAMT Obsidian HUD, collapsible Inspector Rail
 (system/network telemetry, on-demand 3D WGSL Obsidian Globe, CWD-synced
 filesystem browser with safe built-in viewers, and security posture radar),
 and a terminal-safe Command Palette. Operates strictly offline by default
 with zero listening network ports (TCP/UDP) and forbid(unsafe_code).
EOF

cat > "${STAGE_DIR}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "configure" ]; then
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t --ignore-theme-index /usr/share/icons/hicolor >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "${STAGE_DIR}/DEBIAN/postinst"

cat > "${STAGE_DIR}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t --ignore-theme-index /usr/share/icons/hicolor >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "${STAGE_DIR}/DEBIAN/postrm"

chmod 0755 "${STAGE_DIR}" "${STAGE_DIR}/DEBIAN"
# 6. Pack `.deb` with root ownership metadata via fakeroot (falls back to --root-owner-group)
if command -v fakeroot >/dev/null 2>&1; then
    fakeroot dpkg-deb --build "${STAGE_DIR}" "${OUT_DEB}"
else
    dpkg-deb --root-owner-group --build "${STAGE_DIR}" "${OUT_DEB}"
fi

echo "Built Debian package: ${OUT_DEB}"
ls -lh "${OUT_DEB}"
