#!/bin/sh
# Create the self-signed code signing identity used by tauri.conf.json, once
# per build Mac (decision 002). The private key lives only in the login
# keychain. Losing it changes the app's identity, and every user would have to
# grant Input Monitoring again.
set -eu
name="Kinetik Code Signing"
keychain="$HOME/Library/Keychains/login.keychain-db"

if security find-identity -p codesigning "$keychain" | grep -q "\"$name\""; then
  echo "Identity \"$name\" already exists."
  exit 0
fi

umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

cat >"$tmp/req.conf" <<EOF
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = $name
[ext]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
EOF

# The system LibreSSL writes keys that `security import` can read.
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 7300 \
  -config "$tmp/req.conf" -keyout "$tmp/key.pem" -out "$tmp/cert.pem" 2>/dev/null
security import "$tmp/key.pem" -k "$keychain" -T /usr/bin/codesign
security import "$tmp/cert.pem" -k "$keychain" -T /usr/bin/codesign
echo "Created \"$name\"."
