#!/usr/bin/env sh
# Install KIniffel for the current user (no administrator rights required).
set -eu

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
BIN_DIR="$HOME/.local/bin"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/scalable/apps"

if [ ! -f "$SCRIPT_DIR/kiniffel" ]; then
    echo "Fehler: Die Programmdatei 'kiniffel' wurde nicht im selben Ordner wie install.sh gefunden." >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

install -m 755 "$SCRIPT_DIR/kiniffel" "$BIN_DIR/kiniffel"
if [ -f "$SCRIPT_DIR/kiniffel.svg" ]; then
    install -m 644 "$SCRIPT_DIR/kiniffel.svg" "$ICON_DIR/kiniffel.svg"
fi

cat > "$APP_DIR/kiniffel.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=KIniffel
Comment=Würfelspiel für 1 bis 4 Spieler mit Bonusstatus und Computergegner
Exec="$BIN_DIR/kiniffel"
TryExec=$BIN_DIR/kiniffel
Icon=kiniffel
Terminal=false
Categories=Game;BoardGame;
StartupWMClass=kiniffel
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Fertig! KIniffel wurde installiert."
echo "Du findest das Spiel jetzt unter dem Namen 'KIniffel' in deinem Anwendungsmenü"
echo "oder kannst es direkt mit '$BIN_DIR/kiniffel' starten."

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *)
        echo
        echo "Hinweis: '$BIN_DIR' ist nicht in deinem PATH. Für den Start im Terminal"
        echo "verwende bitte den vollständigen Pfad oder ergänze den Ordner in deiner Shell-Konfiguration."
        ;;
esac
