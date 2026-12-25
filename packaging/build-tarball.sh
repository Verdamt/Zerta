#!/usr/bin/env bash
set -euo pipefail
umask 022

# Build a portable `.tar.gz` release archive for Linux x86_64 with an unprivileged installer.
# Usage:
#   ./packaging/build-tarball.sh [path/to/zerta-binary]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
VERSION="$(awk -F'"' '/^version = / {print $2; exit}' "${REPO_ROOT}/Cargo.toml")"
BIN_PATH="${1:-${REPO_ROOT}/target/release/zerta}"
DIST_DIR="${REPO_ROOT}/dist"
ARCHIVE_BASE="zerta-${VERSION}-linux-x86_64"
STAGE_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/zerta-tar.XXXXXX")"
STAGE_DIR="${STAGE_ROOT}/${ARCHIVE_BASE}"
OUT_TAR="${DIST_DIR}/${ARCHIVE_BASE}.tar.gz"

cleanup() {
    rm -rf "${STAGE_ROOT}"
}
trap cleanup EXIT

if [[ ! -x "${BIN_PATH}" ]]; then
    echo "Error: executable zerta binary not found at ${BIN_PATH}" >&2
    exit 1
fi

mkdir -p "${DIST_DIR}" \
    "${STAGE_DIR}/bin" \
    "${STAGE_DIR}/share/applications" \
    "${STAGE_DIR}/share/metainfo" \
    "${STAGE_DIR}/docs"

install -m 0755 "${BIN_PATH}" "${STAGE_DIR}/bin/zerta"
install -m 0644 "${SCRIPT_DIR}/zerta.desktop" "${STAGE_DIR}/share/applications/zerta.desktop"
install -m 0644 "${SCRIPT_DIR}/io.github.verdamt.zerta.metainfo.xml" \
    "${STAGE_DIR}/share/metainfo/io.github.verdamt.zerta.metainfo.xml"

for size in 16 24 32 48 64 128 256 512; do
    src_icon="${REPO_ROOT}/assets/icons/app/zerta-${size}.png"
    install -d "${STAGE_DIR}/share/icons/hicolor/${size}x${size}/apps"
    install -m 0644 "${src_icon}" "${STAGE_DIR}/share/icons/hicolor/${size}x${size}/apps/zerta.png"
done

install -m 0644 "${REPO_ROOT}/README.md" "${STAGE_DIR}/README.md"
install -m 0644 "${REPO_ROOT}/CHANGELOG.md" "${STAGE_DIR}/CHANGELOG.md"
install -m 0644 "${REPO_ROOT}/LICENSE" "${STAGE_DIR}/LICENSE"
install -m 0644 "${REPO_ROOT}/THIRD_PARTY_NOTICES.md" "${STAGE_DIR}/THIRD_PARTY_NOTICES.md"
if [[ -f "${REPO_ROOT}/docs/USER_GUIDE.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/USER_GUIDE.md" "${STAGE_DIR}/docs/USER_GUIDE.md"
fi
if [[ -f "${REPO_ROOT}/docs/INSTALL.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/INSTALL.md" "${STAGE_DIR}/docs/INSTALL.md"
fi
if [[ -f "${REPO_ROOT}/docs/VISUAL_PARITY_REPORT.md" ]]; then
    install -m 0644 "${REPO_ROOT}/docs/VISUAL_PARITY_REPORT.md" "${STAGE_DIR}/docs/VISUAL_PARITY_REPORT.md"
fi

cat > "${STAGE_DIR}/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
umask 022

# Unprivileged ZERTA installer from portable release tarball.
# Override destination with PREFIX=/custom/path (default: ~/.local).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX="${PREFIX:-${HOME}/.local}"
BIN_DIR="${PREFIX}/bin"
APP_DIR="${PREFIX}/share/applications"
ICON_BASE="${PREFIX}/share/icons/hicolor"
META_DIR="${PREFIX}/share/metainfo"

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${META_DIR}"
install -m 0755 "${SCRIPT_DIR}/bin/zerta" "${BIN_DIR}/zerta"

for size in 16 24 32 48 64 128 256 512; do
    install -d "${ICON_BASE}/${size}x${size}/apps"
    install -m 0644 "${SCRIPT_DIR}/share/icons/hicolor/${size}x${size}/apps/zerta.png" \
        "${ICON_BASE}/${size}x${size}/apps/zerta.png"
done

sed \
    -e "s|^TryExec=zerta$|TryExec=${BIN_DIR}/zerta|" \
    -e "s|^Exec=zerta$|Exec=${BIN_DIR}/zerta|" \
    -e "s|^Exec=zerta |Exec=${BIN_DIR}/zerta |" \
    "${SCRIPT_DIR}/share/applications/zerta.desktop" > "${APP_DIR}/zerta.desktop"
chmod 0644 "${APP_DIR}/zerta.desktop"

install -m 0644 "${SCRIPT_DIR}/share/metainfo/io.github.verdamt.zerta.metainfo.xml" \
    "${META_DIR}/io.github.verdamt.zerta.metainfo.xml"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "${APP_DIR}/zerta.desktop"
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t --ignore-theme-index "${ICON_BASE}" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${APP_DIR}" >/dev/null 2>&1 || true
fi

echo "ZERTA installed into ${PREFIX}:"
echo "  Binary:  ${BIN_DIR}/zerta"
echo "  Desktop: ${APP_DIR}/zerta.desktop"
EOF
chmod 0755 "${STAGE_DIR}/install.sh"

cat > "${STAGE_DIR}/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
umask 022

PREFIX="${PREFIX:-${HOME}/.local}"
rm -f "${PREFIX}/bin/zerta" \
      "${PREFIX}/share/applications/zerta.desktop" \
      "${PREFIX}/share/metainfo/io.github.verdamt.zerta.metainfo.xml"
for size in 16 24 32 48 64 128 256 512; do
    rm -f "${PREFIX}/share/icons/hicolor/${size}x${size}/apps/zerta.png"
done
echo "ZERTA removed from ${PREFIX} (user config under ~/.config/zerta preserved)."
EOF
chmod 0755 "${STAGE_DIR}/uninstall.sh"

tar -C "${STAGE_ROOT}" -czf "${OUT_TAR}" "${ARCHIVE_BASE}"
echo "Built release tarball: ${OUT_TAR}"
ls -lh "${OUT_TAR}"
