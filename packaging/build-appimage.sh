#!/usr/bin/env bash
set -euo pipefail
umask 022

# Build a complete AppImage-compliant `dist/ZERTA.AppDir/` directory, and pack
# `dist/zerta-<version>-x86_64.AppImage` automatically when `appimagetool` is installed.
# Usage:
#   ./packaging/build-appimage.sh [path/to/zerta-binary]
#   APPIMAGETOOL=/path/to/appimagetool-x86_64.AppImage ./packaging/build-appimage.sh

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
VERSION="$(awk -F'"' '/^version = / {print $2; exit}' "${REPO_ROOT}/Cargo.toml")"
BIN_PATH="${1:-${REPO_ROOT}/target/release/zerta}"
DIST_DIR="${REPO_ROOT}/dist"
APPDIR="${DIST_DIR}/ZERTA.AppDir"
OUT_APPIMAGE="${DIST_DIR}/zerta-${VERSION}-x86_64.AppImage"

if [[ ! -x "${BIN_PATH}" ]]; then
    echo "Error: executable zerta binary not found at ${BIN_PATH}" >&2
    exit 1
fi

rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin" \
    "${APPDIR}/usr/share/applications" \
    "${APPDIR}/usr/share/metainfo" \
    "${APPDIR}/usr/share/doc/zerta"

install -m 0755 "${BIN_PATH}" "${APPDIR}/usr/bin/zerta"
install -m 0644 "${SCRIPT_DIR}/zerta.desktop" "${APPDIR}/zerta.desktop"
install -m 0644 "${SCRIPT_DIR}/zerta.desktop" "${APPDIR}/usr/share/applications/zerta.desktop"
install -m 0644 "${SCRIPT_DIR}/io.github.verdamt.zerta.metainfo.xml" \
    "${APPDIR}/usr/share/metainfo/io.github.verdamt.zerta.metainfo.xml"

install -m 0644 "${REPO_ROOT}/assets/icons/app/zerta-256.png" "${APPDIR}/zerta.png"
ln -sf "zerta.png" "${APPDIR}/.DirIcon"

for size in 16 24 32 48 64 128 256 512; do
    src_icon="${REPO_ROOT}/assets/icons/app/zerta-${size}.png"
    install -d "${APPDIR}/usr/share/icons/hicolor/${size}x${size}/apps"
    install -m 0644 "${src_icon}" "${APPDIR}/usr/share/icons/hicolor/${size}x${size}/apps/zerta.png"
done

install -m 0644 "${REPO_ROOT}/README.md" "${APPDIR}/usr/share/doc/zerta/README.md"
install -m 0644 "${REPO_ROOT}/LICENSE" "${APPDIR}/usr/share/doc/zerta/LICENSE"
install -m 0644 "${REPO_ROOT}/THIRD_PARTY_NOTICES.md" "${APPDIR}/usr/share/doc/zerta/THIRD_PARTY_NOTICES.md"
if [[ -f "${REPO_ROOT}/docs/INSTALL.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/INSTALL.md" "${APPDIR}/usr/share/doc/zerta/INSTALL.md"
fi

cat > "${APPDIR}/AppRun" <<'EOF'
#!/bin/sh
set -eu
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="${HERE}/usr/bin:${PATH}"
exec "${HERE}/usr/bin/zerta" "$@"
EOF
chmod 0755 "${APPDIR}/AppRun"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "${APPDIR}/zerta.desktop"
fi

TOOL="${APPIMAGETOOL:-}"
if [[ -z "${TOOL}" ]] && command -v appimagetool >/dev/null 2>&1; then
    TOOL="$(command -v appimagetool)"
fi

if [[ -n "${TOOL}" && -x "${TOOL}" ]]; then
    ARCH=x86_64 "${TOOL}" --no-appstream "${APPDIR}" "${OUT_APPIMAGE}"
    chmod 0755 "${OUT_APPIMAGE}"
    echo "Built AppImage: ${OUT_APPIMAGE}"
    ls -lh "${OUT_APPIMAGE}"
else
    echo "Prepared AppImage AppDir: ${APPDIR}"
    echo "Note: 'appimagetool' is not installed on this host, so only ZERTA.AppDir was generated."
    echo "To wrap into ${OUT_APPIMAGE}, install appimagetool and run:"
    echo "  ARCH=x86_64 appimagetool \"${APPDIR}\" \"${OUT_APPIMAGE}\""
fi
