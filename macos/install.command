#!/bin/bash
# Double-click installer for the macOS .app inside the KIniffel DMG.
# Copies KIniffel.app to /Applications (or ~/Applications without write access).
set -euo pipefail

APP_NAME="KIniffel"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SOURCE="$SCRIPT_DIR/$APP_NAME.app"

pause() {
    # Keep the Terminal window open when started by double-click.
    if [ -t 0 ]; then
        read -r -p "Zum Schließen Enter drücken..." _
    fi
}

if [ ! -d "$SOURCE" ]; then
    echo "Fehler: $APP_NAME.app wurde nicht im selben Ordner gefunden." >&2
    echo "Bitte starte install.command direkt aus dem geöffneten KIniffel-DMG." >&2
    pause
    exit 1
fi

if [ -w "/Applications" ]; then
    DEST="/Applications"
else
    DEST="$HOME/Applications"
fi
mkdir -p "$DEST"
TARGET="$DEST/$APP_NAME.app"

if [ -e "$TARGET" ]; then
    read -r -p "$TARGET existiert bereits. Ersetzen? [j/N] " answer
    case "$answer" in
        j|J|y|Y) rm -rf "$TARGET" ;;
        *)
            echo "Abgebrochen."
            pause
            exit 0
            ;;
    esac
fi

cp -R "$SOURCE" "$TARGET"
echo "KIniffel wurde nach $DEST installiert."
echo "Beim ersten Start bitte Rechtsklick auf KIniffel > Öffnen wählen."
open "$DEST"
pause
