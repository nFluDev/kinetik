#!/bin/sh
# Puts the two secrets that cannot be recreated into one encrypted disk image:
# the code signing identity (losing it: every user grants permission again) and
# the updater key (losing it: installed copies can never update).
# Run it yourself in a terminal; you choose the password.
set -eu
cd "$(dirname "$0")/.."

name="Kinetik Code Signing"
key="$HOME/.tauri/kinetik.key"
target="${1:-$HOME/Desktop/Kinetik-anahtar-yedegi.dmg}"
[ -f "$key" ] || { echo "Güncelleme anahtarı bulunamadı: $key" >&2; exit 1; }
case "$target" in /*) ;; *) echo "Yedek için tam yol ver (/ ile başlayan)." >&2; exit 1 ;; esac
case "$target" in "$PWD"/*) echo "Yedek proje klasörüne yazılamaz." >&2; exit 1 ;; esac
[ ! -e "$target" ] || { echo "Bu dosya zaten var: $target" >&2; exit 1; }

trap 'stty echo 2>/dev/null || true' EXIT
stty -echo
printf 'Yedek için yeni bir parola yaz (en az 8 karakter, ekranda görünmez): '
read -r password
printf '\nAynı parolayı tekrar yaz: '
read -r again
printf '\n'
stty echo
[ "$password" = "$again" ] || { echo "Parolalar aynı değil." >&2; exit 1; }
[ "${#password}" -ge 8 ] || { echo "Parola en az 8 karakter olmalı." >&2; exit 1; }

umask 077
tmp=$(mktemp -d)
trap 'stty echo 2>/dev/null || true; rm -rf "$tmp"' EXIT
mkdir "$tmp/backup"

echo "macOS anahtar erişimi için izin isterse Mac parolanı yazıp 'İzin Ver' de."
printf '%s\n' "$password" |
  xcrun swift scripts/export-identity.swift "$name" "$tmp/backup/kinetik-imza.p12"
printf '%s\n' "$password" |
  /usr/bin/openssl pkcs12 -in "$tmp/backup/kinetik-imza.p12" -passin stdin -nodes 2>/dev/null |
  awk '/BEGIN CERTIFICATE/ {c=1} /BEGIN .*PRIVATE KEY/ {k=1} END {exit !(c && k)}' ||
  { echo "İmza yedeği eksik ya da okunamadı." >&2; exit 1; }
cp "$key" "$key.pub" "$tmp/backup/"
cat >"$tmp/backup/GERI-YUKLEME.txt" <<TXT
Kinetik anahtar yedeği.
1) kinetik-imza.p12: çift tıkla, "giriş" (login) anahtar zincirine ekle
   (parola: bu yedeğin parolası).
2) kinetik.key ve kinetik.key.pub: ~/.tauri/ klasörüne kopyala.
TXT

printf '%s' "$password" |
  hdiutil create -quiet -encryption AES-256 -stdinpass -fs HFS+ \
    -volname "Kinetik Yedek" -srcfolder "$tmp/backup" "$target"
echo "Tamam. Yedek: $target"
echo "Bu dosyayı bu Mac dışında bir yere (USB bellek, bulut) kopyala ve parolayı unutma."
