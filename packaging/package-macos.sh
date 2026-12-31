#!/usr/bin/env bash
# macOS: builds the release program, wraps it in Open-EQMS.app with the cartoon pictures and
# makes a .dmg and a .zip. Output: target/installers. Unsigned (Gatekeeper will warn).
set -euo pipefail

VERSION="${1:-${VERSION:-0.2.0-alpha}}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build --release -p open-eqms-desktop

ARCH="$(uname -m)"
OUT="$ROOT/target/installers"
NAME="Open-EQMS-$VERSION-macos-$ARCH"
DISK="$OUT/dmg-root"
APP="$DISK/Open-EQMS.app"
rm -rf "$DISK"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

install -m 0755 target/release/open-eqms-desktop "$APP/Contents/MacOS/open-eqms-desktop"
# Launcher: a Finder start has "/" as working folder; keep journal and settings in Documents.
cat > "$APP/Contents/MacOS/Open-EQMS" <<'LAUNCHER'
#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
work="${HOME}/Documents/Open-EQMS"
mkdir -p "$work"
cd "$work"
exec "$here/open-eqms-desktop" "$@"
LAUNCHER
chmod 0755 "$APP/Contents/MacOS/Open-EQMS"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Open-EQMS</string>
  <key>CFBundleDisplayName</key><string>Open-EQMS</string>
  <key>CFBundleIdentifier</key><string>com.dromation.open-eqms</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION%%-*}</string>
  <key>CFBundleExecutable</key><string>Open-EQMS</string>
  <key>CFBundleIconFile</key><string>open-eqms</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Icon: build an .icns from the 256 px logo (sips and iconutil come with macOS).
ICONSET="$OUT/open-eqms.iconset"
rm -rf "$ICONSET"; mkdir -p "$ICONSET"
LOGO="apps/open-eqms-demo/assets/open-eqms-logo-256.png"
for size in 16 32 64 128 256; do
  sips -z "$size" "$size" "$LOGO" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
done
cp "$ICONSET/icon_32x32.png" "$ICONSET/icon_16x16@2x.png"
cp "$ICONSET/icon_64x64.png" "$ICONSET/icon_32x32@2x.png"
cp "$ICONSET/icon_256x256.png" "$ICONSET/icon_128x128@2x.png"
rm "$ICONSET/icon_64x64.png"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/open-eqms.icns"
rm -rf "$ICONSET"

mkdir -p "$APP/Contents/Resources/doc"
cp LICENSE NOTICE THIRD_PARTY_NOTICES.md docs/USER_GUIDE.md "$APP/Contents/Resources/doc/"
sed "s/@VERSION@/$VERSION/" packaging/README-install.txt > "$DISK/README.txt"

if [ -n "${CARTOONS_DIR:-}" ] && [ -d "$CARTOONS_DIR" ]; then
  mkdir -p "$APP/Contents/Resources/cartoons"
  cp "$CARTOONS_DIR"/*.png "$APP/Contents/Resources/cartoons/"
  echo "Pictures: $(ls "$APP/Contents/Resources/cartoons" | wc -l)"
elif [ "${REQUIRE_CARTOONS:-0}" = "1" ]; then
  echo "REQUIRE_CARTOONS=1 but CARTOONS_DIR is missing" >&2
  exit 1
else
  echo "warning: no picture pack (CARTOONS_DIR): building without cartoons" >&2
fi

ln -s /Applications "$DISK/Applications"
hdiutil create -volname "Open-EQMS $VERSION" -srcfolder "$DISK" -ov -format UDZO "$OUT/$NAME.dmg"
rm "$DISK/Applications"
(cd "$DISK" && ditto -c -k --keepParent Open-EQMS.app "$OUT/$NAME.zip")
rm -rf "$DISK"
(cd "$OUT" && shasum -a 256 ./*.dmg ./*.zip > SHA256-macos.txt)
echo "Disk image: $OUT/$NAME.dmg"
