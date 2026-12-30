// The manifest the updater reads (REQ-061). One universal package serves both
// processor types. Usage: latest-json.js <version> <url> <signature file>
const { readFileSync } = require("node:fs");
const [version, url, signatureFile] = process.argv.slice(2);
const platform = { url, signature: readFileSync(signatureFile, "utf8").trim() };
const manifest = {
  version,
  notes: `Kinetik ${version}`,
  pub_date: new Date().toISOString(),
  platforms: { "darwin-x86_64": platform, "darwin-aarch64": platform },
};
console.log(JSON.stringify(manifest, null, 2));
