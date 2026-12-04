#!/bin/bash
# Build a Linux x86_64 release archive for GitHub Releases.
# The archive contains the binary, the app icon, installer scripts and a short
# German readme. Output is written to app/dist.
set -euo pipefail

APP_NAME="KIniffel"
BIN_NAME="kiniffel"
ARCH="x86_64"
VERSION="${VERSION:-1.0.0}"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIST="$ROOT/dist"
STAGE_NAME="kiniffel-linux-$ARCH"
STAGE="$DIST/$STAGE_NAME"
TARBALL="$DIST/$STAGE_NAME.tar.gz"
CHECKSUM="$TARBALL.sha256"

echo "==> Building release binary ($APP_NAME $VERSION)"
cargo build --release --locked --bin "$BIN_NAME" --manifest-path "$ROOT/Cargo.toml"

echo "==> Staging Linux package: $STAGE"
rm -rf "$STAGE" "$TARBALL" "$CHECKSUM"
mkdir -p "$STAGE"

cp "$ROOT/target/release/$BIN_NAME" "$STAGE/$BIN_NAME"
chmod +x "$STAGE/$BIN_NAME"
cp "$ROOT/assets/icons/kniffel.svg" "$STAGE/kiniffel.svg"
cp "$ROOT/linux/install.sh" "$STAGE/install.sh"
cp "$ROOT/linux/uninstall.sh" "$STAGE/uninstall.sh"
cp "$ROOT/linux/LIESMICH.txt" "$STAGE/LIESMICH.txt"
chmod +x "$STAGE/install.sh" "$STAGE/uninstall.sh"

echo "==> Creating archive: $TARBALL"
tar -C "$DIST" -czf "$TARBALL" "$STAGE_NAME"
rm -rf "$STAGE"

echo "==> Writing checksum: $CHECKSUM"
( cd "$DIST" && sha256sum "$(basename "$TARBALL")" > "$(basename "$CHECKSUM")" )

echo "==> Done: $TARBALL"
