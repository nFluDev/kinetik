#!/bin/sh
# Regenerate src-tauri/icons from the SVG sources in scripts/.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
npx tauri icon scripts/app-icon.svg -o "$tmp/app"
npx tauri icon scripts/tray-icon.svg -o "$tmp/tray" -p 36
for f in 32x32.png 128x128.png 128x128@2x.png icon.icns icon.ico; do
  cp "$tmp/app/$f" "src-tauri/icons/$f"
done
cp "$tmp/tray/36x36.png" src-tauri/icons/tray.png
xcrun swift scripts/dmg-background.swift src-tauri/icons/dmg-background.png
