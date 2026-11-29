#!/bin/bash
# Build a macOS .app bundle and wrap it in a .dmg (Apple Silicon + Intel-friendly staging).
# Everything is produced inside app/dist. No network, no signing identity required:
# the bundle is ad-hoc signed so it launches on Apple Silicon; it is NOT notarized.
set -euo pipefail

APP_NAME="Kniffel"
BIN_NAME="kniffel"
BUNDLE_ID="app.kniffel"
VERSION="1.0.0"
BUILD_NUMBER="1"
MIN_MACOS="11.0"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIST="$ROOT/dist"
BUNDLE="$DIST/$APP_NAME.app"
STAGING="$DIST/dmg-staging"
DMG="$DIST/$APP_NAME.dmg"

echo "==> Building release binary"
cargo build --release --bin "$BIN_NAME" --manifest-path "$ROOT/Cargo.toml"

echo "==> Creating app bundle: $BUNDLE"
rm -rf "$BUNDLE" "$STAGING" "$DMG"
mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"
cp "$ROOT/target/release/$BIN_NAME" "$BUNDLE/Contents/MacOS/$BIN_NAME"
chmod +x "$BUNDLE/Contents/MacOS/$BIN_NAME"

cat > "$BUNDLE/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$APP_NAME</string>
    <key>CFBundleDisplayName</key><string>$APP_NAME</string>
    <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
    <key>CFBundleVersion</key><string>$BUILD_NUMBER</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleExecutable</key><string>$BIN_NAME</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>CFBundleIconName</key><string>AppIcon</string>
    <key>LSMinimumSystemVersion</key><string>$MIN_MACOS</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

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
mkdir -p "$STAGING"
cp -R "$BUNDLE" "$STAGING/$APP_NAME.app"
ln -sfn /Applications "$STAGING/Applications"

echo "==> Creating DMG: $DMG"
hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$STAGING" \
    -ov \
    -format UDZO \
    "$DMG" >/dev/null

rm -rf "$STAGING"
echo "==> Done: $DMG"
