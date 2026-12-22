#!/usr/bin/env bash
set -euo pipefail

# Build all ZERTA Linux release artifacts (`.deb`, `.tar.gz`, `ZERTA.AppDir` / `.AppImage`)
# and write `dist/SHA256SUMS.txt`.
# Usage:
#   ./packaging/build-release.sh [path/to/zerta-binary]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
BIN_PATH="${1:-${REPO_ROOT}/target/release/zerta}"
DIST_DIR="${REPO_ROOT}/dist"

"${SCRIPT_DIR}/build-deb.sh" "${BIN_PATH}"
"${SCRIPT_DIR}/build-tarball.sh" "${BIN_PATH}"
"${SCRIPT_DIR}/build-appimage.sh" "${BIN_PATH}"

cd "${DIST_DIR}"
rm -f SHA256SUMS.txt
shopt -s nullglob
artifacts=(zerta_*.deb zerta-*.tar.gz zerta-*.AppImage)
if [[ ${#artifacts[@]} -gt 0 ]]; then
    sha256sum "${artifacts[@]}" > SHA256SUMS.txt
    echo "--- SHA256SUMS.txt ---"
    cat SHA256SUMS.txt
fi
