#!/bin/sh
# One command release (REQ-062): test, build the universal app, sign the app
# and the update package, write latest.json, then ask before publishing.
# Set the new version in package.json and src-tauri/Cargo.toml and commit first.
set -eu
cd "$(dirname "$0")/.."

repo="nFluDev/kinetik"
# The one certificate users' Input Monitoring grants are tied to (REQ-063).
# A new certificate with the same name is not good enough.
certificate="5b7fbfa9ddcb5f9fcac8b6b7d86f5f6fefcf0147"
key="${KINETIK_UPDATER_KEY:-$HOME/.tauri/kinetik.key}"
fail() {
  echo "release: $1" >&2
  exit 1
}

version=$(node -p 'require("./package.json").version')
tag="v$version"
# A pre-release would be offered to everyone as the latest version.
case "$version" in *-*) fail "no pre-release versions" ;; esac
grep -qx "version = \"$version\"" src-tauri/Cargo.toml ||
  fail "src-tauri/Cargo.toml does not say version $version"
[ -f "$key" ] || fail "updater key not found: $key"
# Installed copies reject anything signed with another key.
[ "$(cat "$key.pub")" = "$(node -p 'require("./src-tauri/tauri.conf.json").plugins.updater.pubkey')" ] ||
  fail "$key does not belong to the public key in tauri.conf.json"
[ -z "$(git status --porcelain)" ] || fail "commit your changes first"
commit=$(git rev-parse HEAD)

npm test

rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
out="src-tauri/target/universal-apple-darwin/release/bundle"
rm -rf "$out"
# Keeps this Mac's user name and folders out of the published program.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" \
  TAURI_SIGNING_PRIVATE_KEY=$(cat "$key") TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
  npx tauri build --target universal-apple-darwin \
  --config '{"bundle":{"createUpdaterArtifacts":true}}'

app="$out/macos/Kinetik.app"
codesign --verify --deep --strict "$app"
if grep -aqF "$HOME" "$app/Contents/MacOS/kinetik"; then
  fail "the program still contains paths from $HOME"
fi
codesign --verify -R="certificate leaf = H\"$certificate\"" "$app" ||
  fail "the app is not signed with the released \"Kinetik Code Signing\" certificate"

dist="dist/$version"
rm -rf "$dist"
mkdir -p "$dist"
cp "$out/macos/Kinetik.app.tar.gz" "$out/macos/Kinetik.app.tar.gz.sig" "$dist/"
cp "$out/dmg/Kinetik_${version}_universal.dmg" "$dist/"
node scripts/latest-json.js "$version" \
  "https://github.com/$repo/releases/download/$tag/Kinetik.app.tar.gz" \
  "$dist/Kinetik.app.tar.gz.sig" >"$dist/latest.json"
echo "Built $tag in $dist/"

printf 'Publish %s to https://github.com/%s? Type "yes": ' "$tag" "$repo"
read -r answer || answer=""
if [ "$answer" != "yes" ]; then
  echo "Not published."
  exit 0
fi

[ "$(git branch --show-current)" = "main" ] || fail "publish from main"
[ "$(git rev-parse HEAD)" = "$commit" ] || fail "new commits since the build, run again"
gh repo view "$repo" >/dev/null || fail "the GitHub repository does not exist"
git push "https://github.com/$repo.git" main
gh release create "$tag" --repo "$repo" --target "$commit" \
  --title "Kinetik $version" --notes "Install and first launch: https://github.com/$repo#install" \
  "$dist/Kinetik_${version}_universal.dmg" "$dist/Kinetik.app.tar.gz" \
  "$dist/Kinetik.app.tar.gz.sig" "$dist/latest.json"
echo "Published $tag."
