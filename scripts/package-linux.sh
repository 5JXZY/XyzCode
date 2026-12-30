#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-v1.0.0}"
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
PKG_NAME="XyzCode-${VERSION}-linux-${ARCH}"
STAGE_DIR="$DIST_DIR/$PKG_NAME"
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR" "$DIST_DIR"

cp "$STUDIO_BIN" "$STAGE_DIR/xyzcode-studio"
cp "$CLI_BIN" "$STAGE_DIR/xyzcode"
chmod +x "$STAGE_DIR/xyzcode-studio" "$STAGE_DIR/xyzcode"

ICON_SRC="$REPO_ROOT/crates/focusdeck-app/icon-light-180.png"
[[ -f "$ICON_SRC" ]] && cp "$ICON_SRC" "$STAGE_DIR/xyzcode.png"

cat > "$STAGE_DIR/xyzcode.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=XyzCode
Comment=100% Pure Rust Native AI Focus Workbench
Exec=xyzcode-studio
Icon=xyzcode
Terminal=false
Categories=Development;IDE;Utility;
EOF

cat > "$STAGE_DIR/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/256x256/apps"
install -m 755 "$SRC/xyzcode-studio" "$HOME/.local/bin/xyzcode-studio"
install -m 755 "$SRC/xyzcode" "$HOME/.local/bin/xyzcode"
[[ -f "$SRC/xyzcode.png" ]] && install -m 644 "$SRC/xyzcode.png" "$HOME/.local/share/icons/hicolor/256x256/apps/xyzcode.png"
install -m 644 "$SRC/xyzcode.desktop" "$HOME/.local/share/applications/xyzcode.desktop"
echo "Installed XyzCode to ~/.local/bin (ensure ~/.local/bin is in PATH)."
EOF
chmod +x "$STAGE_DIR/install.sh"

TAR_PATH="$DIST_DIR/${PKG_NAME}.tar.gz"
rm -f "$TAR_PATH"
tar -czf "$TAR_PATH" -C "$DIST_DIR" "$PKG_NAME"
rm -rf "$STAGE_DIR"

sha256sum "$TAR_PATH" > "$DIST_DIR/SHA256SUMS-linux-${ARCH}.txt"
echo "PACKAGED: $TAR_PATH"
