#!/bin/bash
# Remove a KIniffel installation from /Applications or ~/Applications.
set -euo pipefail

APP_NAME="KIniffel"
REMOVED=0

for dir in "/Applications" "$HOME/Applications"; do
    target="$dir/$APP_NAME.app"
    if [ -d "$target" ]; then
        rm -rf "$target"
        echo "Entfernt: $target"
        REMOVED=1
    fi
done

if [ "$REMOVED" -eq 0 ]; then
    echo "Keine KIniffel-Installation in /Applications oder ~/Applications gefunden."
fi

if [ -t 0 ]; then
    read -r -p "Zum Schließen Enter drücken..." _
fi
