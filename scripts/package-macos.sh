#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-v3.5.0}"
TARGET="${2:-}"
ARCH="${3:-$(uname -m)}"
SKIP_BUILD="${4:-}"

if [[ "$ARCH" == "x86_64" ]]; then ARCH="x64"; fi
if [[ "$ARCH" == "aarch64" ]]; then ARCH="arm64"; fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

if [[ "$SKIP_BUILD" != "--skip-build" ]]; then
  export RUSTFLAGS="-D warnings"
  if [[ -n "$TARGET" ]]; then
    cargo build --release --target "$TARGET" --bin xyzcode-studio --bin xyzcode
  else
    cargo build --release --bin xyzcode-studio --bin xyzcode
  fi
fi

if [[ -n "$TARGET" ]]; then
  BIN_DIR="$REPO_ROOT/target/$TARGET/release"
else
  BIN_DIR="$REPO_ROOT/target/release"
fi

STUDIO_BIN="$BIN_DIR/xyzcode-studio"
CLI_BIN="$BIN_DIR/xyzcode"
[[ -f "$STUDIO_BIN" ]] || { echo "Missing binary: $STUDIO_BIN" >&2; exit 1; }
[[ -f "$CLI_BIN" ]] || { echo "Missing binary: $CLI_BIN" >&2; exit 1; }

DIST_DIR="$REPO_ROOT/dist"
STAGE_DIR="$DIST_DIR/stage-macos-$ARCH"
APP_DIR="$STAGE_DIR/XyzCode.app"
rm -rf "$STAGE_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources" "$DIST_DIR"

cp "$STUDIO_BIN" "$APP_DIR/Contents/MacOS/xyzcode-studio"
cp "$CLI_BIN" "$APP_DIR/Contents/MacOS/xyzcode"
chmod +x "$APP_DIR/Contents/MacOS/xyzcode-studio" "$APP_DIR/Contents/MacOS/xyzcode"

ICON_SRC="$REPO_ROOT/crates/focusdeck-app/icon-light-180.png"
if [[ -f "$ICON_SRC" ]]; then
  cp "$ICON_SRC" "$APP_DIR/Contents/Resources/AppIcon.png"
  if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    ICONSET="$STAGE_DIR/AppIcon.iconset"
    mkdir -p "$ICONSET"
    for sz in 16 32 128 256 512; do
      sips -z "$sz" "$sz" "$ICON_SRC" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null 2>&1 || true
      sz2=$((sz * 2))
      sips -z "$sz2" "$sz2" "$ICON_SRC" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null 2>&1 || true
    done
    iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/AppIcon.icns" || true
    rm -rf "$ICONSET"
  fi
fi

CLEAN_VER="${VERSION#v}"
cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>XyzCode</string>
  <key>CFBundleDisplayName</key><string>XyzCode</string>
  <key>CFBundleIdentifier</key><string>dev.xyzcode.studio</string>
  <key>CFBundleVersion</key><string>${CLEAN_VER}</string>
  <key>CFBundleShortVersionString</key><string>${CLEAN_VER}</string>
  <key>CFBundleExecutable</key><string>xyzcode-studio</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
EOF

# Ad-hoc local sign so Apple Silicon Gatekeeper launches cleanly
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR" || true
fi

ln -s /Applications "$STAGE_DIR/Applications"
DMG_PATH="$DIST_DIR/XyzCode-${VERSION}-macos-${ARCH}.dmg"
rm -f "$DMG_PATH"
if command -v hdiutil >/dev/null 2>&1; then
  hdiutil create -volname "XyzCode ${VERSION}" -srcfolder "$STAGE_DIR" -ov -format UDZO "$DMG_PATH"
  shasum -a 256 "$DMG_PATH" > "$DIST_DIR/SHA256SUMS-macos-${ARCH}.txt"
  echo "PACKAGED: $DMG_PATH"
else
  TAR_PATH="$DIST_DIR/XyzCode-${VERSION}-macos-${ARCH}.tar.gz"
  tar -czf "$TAR_PATH" -C "$STAGE_DIR" XyzCode.app
  echo "PACKAGED: $TAR_PATH"
fi

rm -rf "$STAGE_DIR"
