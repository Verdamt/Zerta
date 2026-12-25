#!/usr/bin/env bash
set -euo pipefail

# Install ZERTA desktop entry, multi-resolution Hicolor icons, and local CLI launcher
# for the current Linux user (~/.local/bin, ~/.local/share/icons/hicolor, ~/.local/share/applications).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
ICON_SRC_DIR="${REPO_ROOT}/assets/icons/app"

if [[ -x "${1:-}" ]]; then
    BIN_SOURCE="$(realpath "$1")"
elif [[ -x "${REPO_ROOT}/target/release/zerta" ]]; then
    BIN_SOURCE="${REPO_ROOT}/target/release/zerta"
elif [[ -x "${REPO_ROOT}/target/debug/zerta" ]]; then
    BIN_SOURCE="${REPO_ROOT}/target/debug/zerta"
else
    echo "Error: compiled zerta binary not found. Run 'cargo build --bin zerta' first." >&2
    exit 1
fi

LOCAL_BIN_DIR="${HOME}/.local/bin"
LOCAL_APP_DIR="${HOME}/.local/share/applications"
LOCAL_ICON_BASE="${HOME}/.local/share/icons/hicolor"

mkdir -p "${LOCAL_BIN_DIR}" "${LOCAL_APP_DIR}"

# 1. Symlink zerta binary into ~/.local/bin/zerta (avoids duplicating large debug binaries)
ln -sfn "${BIN_SOURCE}" "${LOCAL_BIN_DIR}/zerta"

# 2. Install multi-resolution PNG icons into Hicolor icon theme
for size in 16 24 32 48 64 128 256 512; do
    src_png="${ICON_SRC_DIR}/zerta-${size}.png"
    if [[ ! -f "${src_png}" ]]; then
        echo "Error: missing icon asset ${src_png}" >&2
        exit 1
    fi
    dest_dir="${LOCAL_ICON_BASE}/${size}x${size}/apps"
    mkdir -p "${dest_dir}"
    install -m 0644 "${src_png}" "${dest_dir}/zerta.png"
done

# 3. Install freedesktop .desktop launcher (StartupWMClass=zerta matches Wayland app_id)
DESKTOP_FILE="${LOCAL_APP_DIR}/zerta.desktop"
cat > "${DESKTOP_FILE}" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=ZERTA
GenericName=Security Cockpit Terminal
Comment=Offline-first Rust-native security cockpit terminal emulator with telemetry and 3D Obsidian Globe
TryExec=${LOCAL_BIN_DIR}/zerta
Exec=${LOCAL_BIN_DIR}/zerta
Icon=zerta
Terminal=false
StartupNotify=true
StartupWMClass=zerta
Categories=System;TerminalEmulator;Monitor;
Keywords=zerta;terminal;shell;security;monitor;verdamt;
Actions=Windowed;OpenGL;NoIntro;

[Desktop Action Windowed]
Name=Open in Windowed Mode
Exec=${LOCAL_BIN_DIR}/zerta --windowed

[Desktop Action OpenGL]
Name=Open with OpenGL Renderer
Exec=${LOCAL_BIN_DIR}/zerta --renderer opengl

[Desktop Action NoIntro]
Name=Open Without Boot Intro
Exec=${LOCAL_BIN_DIR}/zerta --nointro
EOF
chmod 0644 "${DESKTOP_FILE}"

# 4. Validate and refresh desktop & icon caches when available
if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "${DESKTOP_FILE}"
fi

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t --ignore-theme-index "${LOCAL_ICON_BASE}" >/dev/null 2>&1 || true
fi

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${LOCAL_APP_DIR}" >/dev/null 2>&1 || true
fi

echo "ZERTA desktop integration installed:"
echo "  Binary:   ${LOCAL_BIN_DIR}/zerta -> ${BIN_SOURCE}"
echo "  Desktop:  ${DESKTOP_FILE}"
echo "  Icons:    ${LOCAL_ICON_BASE}/{16..512}/apps/zerta.png"
