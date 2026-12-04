#!/bin/bash
# Build a macOS .app bundle and wrap it in a .dmg.
# Everything is produced inside app/dist. No network and no signing identity
# required: the bundle is ad-hoc signed so it launches on Apple Silicon, but it
# is NOT notarized.
set -euo pipefail

APP_NAME="KIniffel"
[[ "$(arch)" == "arm64" ]] && ARCH="silicon" || ARCH="intel"
PCK_NAME="kiniffel-macos-$ARCH.dmg"
BIN_NAME="kiniffel"
BUNDLE_ID="app.kiniffel"
VERSION="${VERSION:-1.0.0}"
BUILD_NUMBER="${BUILD_NUMBER:-1}"
MIN_MACOS="11.0"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIST="$ROOT/dist"
BUNDLE="$DIST/$APP_NAME.app"
STAGING="$DIST/dmg-staging"
DMG="$DIST/$PCK_NAME" #"$DIST/$APP_NAME.dmg"
CHECKSUM="$DMG.sha256"

echo "==> Building release binary ($APP_NAME $VERSION)"
cargo build --release --locked --bin "$BIN_NAME" --manifest-path "$ROOT/Cargo.toml"

echo "==> Creating app bundle: $BUNDLE"
rm -rf "$BUNDLE" "$STAGING" "$DMG" "$CHECKSUM"
mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"
cp "$ROOT/target/release/$BIN_NAME" "$BUNDLE/Contents/MacOS/$BIN_NAME"
chmod +x "$BUNDLE/Contents/MacOS/$BIN_NAME"

echo "==> Writing Info.plist"
sed \
    -e "s/__APP_NAME__/$APP_NAME/g" \
    -e "s/__BIN_NAME__/$BIN_NAME/g" \
    -e "s/__BUNDLE_ID__/$BUNDLE_ID/g" \
    -e "s/__VERSION__/$VERSION/g" \
    -e "s/__BUILD_NUMBER__/$BUILD_NUMBER/g" \
    -e "s/__MIN_MACOS__/$MIN_MACOS/g" \
    "$ROOT/macos/Info.plist" > "$BUNDLE/Contents/Info.plist"

echo "==> Generating app icon (AppIcon.icns)"
ICONSET="$DIST/$APP_NAME.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
SVG="$ROOT/assets/icons/kniffel.svg"
if [ -f "$SVG" ] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    BIGPNG="$DIST/icon-1024.png"
    sips -s format png "$SVG" --out "$BIGPNG" -Z 1024 >/dev/null 2>&1 || true
    if [ -f "$BIGPNG" ]; then
        # name:size pairs required by iconutil
        for spec in "icon_16x16:16" "icon_16x16@2x:32" "icon_32x32:32" "icon_32x32@2x:64" \
                    "icon_128x128:128" "icon_128x128@2x:256" "icon_256x256:256" "icon_256x256@2x:512" \
                    "icon_512x512:512" "icon_512x512@2x:1024"; do
            name="${spec%%:*}"; size="${spec##*:}"
            sips -z "$size" "$size" "$BIGPNG" --out "$ICONSET/$name.png" >/dev/null 2>&1 || true
        done
        iconutil -c icns "$ICONSET" -o "$BUNDLE/Contents/Resources/AppIcon.icns" >/dev/null 2>&1 || true
    fi
    rm -rf "$ICONSET" "$BIGPNG"
fi

echo "==> Ad-hoc code signing"
if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$BUNDLE" >/dev/null 2>&1 || true
fi

echo "==> Staging DMG"
case "$(uname -m)" in
    arm64|aarch64) ARCH_NAME="Apple Silicon (arm64)" ;;
    x86_64)        ARCH_NAME="Intel (x86_64)" ;;
    *)             ARCH_NAME="$(uname -m)" ;;
esac
mkdir -p "$STAGING"
cp -R "$BUNDLE" "$STAGING/$APP_NAME.app"
ln -sfn /Applications "$STAGING/Applications"
sed "s/__ARCH__/$ARCH_NAME/g" "$ROOT/macos/LIESMICH.txt" > "$STAGING/LIESMICH.txt"
cp "$ROOT/macos/install.command" "$STAGING/install.command"
cp "$ROOT/macos/uninstall.command" "$STAGING/uninstall.command"
chmod +x "$STAGING/install.command" "$STAGING/uninstall.command"

echo "==> Creating DMG: $DMG"
hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$STAGING" \
    -ov \
    -format UDZO \
    "$DMG" >/dev/null

rm -rf "$STAGING"

echo "==> Writing checksum: $CHECKSUM"
( cd "$DIST" && shasum -a 256 "$(basename "$DMG")" > "$(basename "$CHECKSUM")" )

echo "==> Done: $DMG"
