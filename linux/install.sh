#!/usr/bin/env sh
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

if [ ! -f "$SCRIPT_DIR/kniffel" ]; then
    echo "Fehler: Die Programmdatei 'kniffel' wurde nicht im selben Ordner wie install.sh gefunden." >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

cp "$SCRIPT_DIR/kniffel" "$BIN_DIR/kniffel"
chmod +x "$BIN_DIR/kniffel"

if [ -f "$SCRIPT_DIR/kniffel.svg" ]; then
    cp "$SCRIPT_DIR/kniffel.svg" "$ICON_DIR/kniffel.svg"
fi

cat > "$APP_DIR/kniffel.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Kniffel
Comment=Würfelspiel für 1 bis 4 Spieler mit Bonusstatus und Computergegner
Exec=$BIN_DIR/kniffel
Icon=kniffel
Terminal=false
Categories=Game;BoardGame;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Fertig! Kniffel wurde installiert."
echo "Du findest das Spiel jetzt unter dem Namen 'Kniffel' in deinem Anwendungsmenü"
echo "oder kannst es direkt mit '$BIN_DIR/kniffel' starten."
