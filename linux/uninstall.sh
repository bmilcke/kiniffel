#!/usr/bin/env sh
# Remove a per-user installation created by install.sh.
set -eu

BIN_DIR="$HOME/.local/bin"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/scalable/apps"

rm -f "$BIN_DIR/kiniffel"
rm -f "$APP_DIR/kiniffel.desktop"
rm -f "$ICON_DIR/kiniffel.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi

echo "KIniffel wurde vollständig entfernt."
