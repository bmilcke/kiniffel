#!/bin/bash
# Build the Windows x86_64 release artifacts for GitHub Releases.
#
# Outputs inside app/dist:
#   kiniffel-windows-x86_64.zip       portable version (folder + EXE + LIESMICH)
#   kiniffel-windows-x86_64.zip.sha256
#   KIniffel-Setup.exe                Inno Setup installer
#   KIniffel-Setup.exe.sha256
#
# Run this from Git Bash on Windows. Inno Setup 6 or 7 must be installed for
# the installer; set SKIP_INSTALLER=1 to build only the ZIP.
set -euo pipefail

APP_NAME="KIniffel"
BIN_NAME="kiniffel"
ARCH="x86_64"
VERSION="${VERSION:-1.0.0}"
VERSION="${VERSION#v}"

# Inno Setup's VersionInfoVersion needs up to four numeric components.
VERSION_CORE="${VERSION%%[+-]*}"
VERSION_NUMERIC="$VERSION_CORE"
case "$VERSION_NUMERIC" in
    *.*.*.*) ;;
    *.*.*)   VERSION_NUMERIC="$VERSION_NUMERIC.0" ;;
    *.*)     VERSION_NUMERIC="$VERSION_NUMERIC.0.0" ;;
    *)       VERSION_NUMERIC="$VERSION_NUMERIC.0.0.0" ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIST="$ROOT/dist"
STAGE_NAME="kiniffel-windows-$ARCH"
STAGE="$DIST/$STAGE_NAME"
ZIP="$DIST/$STAGE_NAME.zip"
ZIP_CHECKSUM="$ZIP.sha256"
SETUP="$DIST/$APP_NAME-Setup.exe"
SETUP_CHECKSUM="$SETUP.sha256"
ICON="$DIST/kiniffel.ico"

POWERSHELL="${POWERSHELL:-powershell}"

to_win_path() {
    if command -v cygpath >/dev/null 2>&1; then
        cygpath -w "$1"
    else
        printf '%s' "$1"
    fi
}

find_iscc() {
    if [ -n "${ISCC:-}" ]; then
        if [ -f "$ISCC" ]; then
            printf '%s\n' "$ISCC"
            return 0
        fi
        if command -v "$ISCC" >/dev/null 2>&1; then
            command -v "$ISCC"
            return 0
        fi
    fi

    local candidates=(
        "/c/Program Files (x86)/Inno Setup 7/ISCC.exe"
        "/c/Program Files/Inno Setup 7/ISCC.exe"
        "$HOME/AppData/Local/Programs/Inno Setup 7/ISCC.exe"
        "/c/Program Files (x86)/Inno Setup 6/ISCC.exe"
        "/c/Program Files/Inno Setup 6/ISCC.exe"
        "$HOME/AppData/Local/Programs/Inno Setup 6/ISCC.exe"
        "/c/Program Files (x86)/Inno Setup 5/ISCC.exe"
        "/c/Program Files/Inno Setup 5/ISCC.exe"
    )
    local candidate
    for candidate in "${candidates[@]}"; do
        if [ -f "$candidate" ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done

    if command -v iscc >/dev/null 2>&1; then
        command -v iscc
        return 0
    fi
    if command -v ISCC >/dev/null 2>&1; then
        command -v ISCC
        return 0
    fi
    if command -v where.exe >/dev/null 2>&1; then
        candidate="$(where.exe ISCC.exe 2>/dev/null | head -n 1 | tr -d '\r')"
        if [ -n "$candidate" ] && [ -f "$candidate" ]; then
            if command -v cygpath >/dev/null 2>&1; then
                cygpath -u "$candidate"
            else
                printf '%s\n' "$candidate"
            fi
            return 0
        fi
    fi

    return 1
}

write_checksum() {
    local file="$1"
    local name
    name="$(basename "$file")"

    if command -v sha256sum >/dev/null 2>&1; then
        ( cd "$DIST" && sha256sum "$name" > "$name.sha256" )
        return
    fi

    local file_win
    file_win="$(to_win_path "$file")"
    HASH_FILE="$file_win" \
    HASH_NAME="$name" \
    HASH_OUT="$(to_win_path "$file.sha256")" \
        "$POWERSHELL" -NoProfile -NonInteractive -Command \
        "\$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath \$env:HASH_FILE).Hash.ToLower(); [IO.File]::WriteAllText(\$env:HASH_OUT, \$hash + '  ' + \$env:HASH_NAME + [Environment]::NewLine)"
}

echo "==> Building release binary ($APP_NAME $VERSION)"
cargo build --release --locked --bin "$BIN_NAME" --manifest-path "$ROOT/Cargo.toml"

echo "==> Staging Windows package: $STAGE"
rm -rf "$STAGE" "$ZIP" "$ZIP_CHECKSUM" "$SETUP" "$SETUP_CHECKSUM" "$ICON"
mkdir -p "$STAGE"

cp "$ROOT/target/release/$BIN_NAME.exe" "$STAGE/$BIN_NAME.exe"
cp "$ROOT/windows/LIESMICH.txt" "$STAGE/LIESMICH.txt"

echo "==> Generating Windows icon"
"$POWERSHELL" -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$(to_win_path "$ROOT/windows/make-icon.ps1")" \
    -OutputPath "$(to_win_path "$ICON")"
cp "$ICON" "$STAGE/kiniffel.ico"

echo "==> Creating archive: $ZIP"
STAGE_WIN="$(to_win_path "$STAGE")" \
ZIP_WIN="$(to_win_path "$ZIP")" \
    "$POWERSHELL" -NoProfile -NonInteractive -Command \
    "Add-Type -AssemblyName System.IO.Compression.FileSystem; [IO.Compression.ZipFile]::CreateFromDirectory(\$env:STAGE_WIN, \$env:ZIP_WIN, [IO.Compression.CompressionLevel]::Optimal, \$true)"

echo "==> Writing checksum: $ZIP_CHECKSUM"
write_checksum "$ZIP"

if [ "${SKIP_INSTALLER:-0}" = "1" ]; then
    echo "==> Skipping installer because SKIP_INSTALLER=1"
else
    ISCC_BIN="$(find_iscc || true)"
    if [ -z "$ISCC_BIN" ]; then
        echo "Fehler: Inno Setup (ISCC.exe) wurde nicht gefunden." >&2
        echo "Installiere Inno Setup 6 oder 7 von https://jrsoftware.org/isdl.php" >&2
        echo "oder setze ISCC auf den vollständigen Pfad zu ISCC.exe." >&2
        echo "Nur das ZIP bauen: SKIP_INSTALLER=1 bash package-windows.sh" >&2
        exit 1
    fi

    echo "==> Building Windows installer: $SETUP"
    MSYS_NO_PATHCONV=1 "$ISCC_BIN" \
        "/DMyAppVersion=$VERSION" \
        "/DMyAppVersionNumeric=$VERSION_NUMERIC" \
        "/DIconFile=$(to_win_path "$ICON")" \
        "$(to_win_path "$ROOT/windows/kiniffel.iss")"

    if [ ! -f "$SETUP" ]; then
        echo "Fehler: Inno Setup hat $SETUP nicht erzeugt." >&2
        exit 1
    fi

    echo "==> Writing checksum: $SETUP_CHECKSUM"
    write_checksum "$SETUP"
fi

rm -f "$ICON"

echo
echo "==> Done:"
printf '    %s\n' "$ZIP" "$ZIP_CHECKSUM"
if [ -f "$SETUP" ]; then
    printf '    %s\n' "$SETUP" "$SETUP_CHECKSUM"
fi
