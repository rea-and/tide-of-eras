#!/usr/bin/env bash
# Build Tide of Eras as a native Apple Silicon (arm64) macOS app bundle.
#
#   platforms/macos/build.sh          # dist/Tide of Eras.app
#   platforms/macos/build.sh --dmg    # also a disk image, dist/TideOfEras-<version>-macOS-arm64.dmg
set -euo pipefail
cd "$(dirname "$0")/../.."

APP="dist/Tide of Eras.app"
BIN=tide_of_eras
DMG=0
[[ "${1:-}" == "--dmg" ]] && DMG=1
TARGET=aarch64-apple-darwin

echo "==> Regenerating maps"
python3 tools/mapgen.py

echo "==> Building release binary ($TARGET)"
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo build --release --target "$TARGET" 2>/dev/null || cargo build --release
EXE="target/$TARGET/release/$BIN"
[ -f "$EXE" ] || EXE="target/release/$BIN"

echo "==> Creating app bundle"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$EXE" "$APP/Contents/MacOS/$BIN"

echo "==> Generating icon"
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
"$EXE" --icon "$ICONSET/icon_1024.png"
for s in 16 32 128 256 512; do
  sips -z $s $s "$ICONSET/icon_1024.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d "$ICONSET/icon_1024.png" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
rm "$ICONSET/icon_1024.png"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Tide of Eras</string>
  <key>CFBundleDisplayName</key><string>Tide of Eras</string>
  <key>CFBundleExecutable</key><string>$BIN</string>
  <key>CFBundleIdentifier</key><string>com.tideoferas.game</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.role-playing-games</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

echo "==> Ad-hoc signing"
codesign --force --deep -s - "$APP"

echo "==> Done: $APP"
file "$APP/Contents/MacOS/$BIN"

if [[ $DMG == 1 ]]; then
  echo "==> Disk image"
  OUT="dist/TideOfEras-$VERSION-macOS-arm64.dmg"
  STAGE="$(mktemp -d)"
  chmod 755 "$STAGE"  # becomes the root folder of the image
  ditto "$APP" "$STAGE/Tide of Eras.app"
  ln -s /Applications "$STAGE/Applications"
  hdiutil create -volname "Tide of Eras" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$OUT"
  rm -rf "$STAGE"
  echo "==> Done: $OUT"
fi
