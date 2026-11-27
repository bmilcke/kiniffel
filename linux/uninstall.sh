#!/usr/bin/env sh
set -eu

rm -f "$HOME/.local/bin/kniffel"
rm -f "$HOME/.local/share/applications/kniffel.desktop"
rm -f "$HOME/.local/share/icons/hicolor/scalable/apps/kniffel.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

echo "Kniffel wurde vollständig entfernt."
