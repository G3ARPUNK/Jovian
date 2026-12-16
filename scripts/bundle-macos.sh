#!/bin/sh
# Builds Jovian in release mode and creates target/release/Jovian.app (with the icon).
# Usage: ./scripts/bundle-macos.sh [--install]   (--install copies the app to /Applications)
set -e
cd "$(dirname "$0")/.."

cargo build --release -p jovian

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP=target/release/Jovian.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/jovian "$APP/Contents/MacOS/jovian"
cp app/assets/jovian.icns "$APP/Contents/Resources/jovian.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Jovian</string>
  <key>CFBundleDisplayName</key><string>Jovian</string>
  <key>CFBundleIdentifier</key><string>local.jovian.notes</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleExecutable</key><string>jovian</string>
  <key>CFBundleIconFile</key><string>jovian</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

echo "App créée : $APP"
if [ "$1" = "--install" ]; then
  rm -rf /Applications/Jovian.app
  cp -R "$APP" /Applications/
  echo "Installée dans /Applications/Jovian.app"
fi
