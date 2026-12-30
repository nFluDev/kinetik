// Writes one code signing identity (certificate and private key) to a
// password protected .p12, leaving every other identity alone.
// Usage: export-identity.swift <name> <output> ; the password is read from stdin.
import Foundation
import Security

let arguments = CommandLine.arguments
guard arguments.count == 3, let password = readLine(), !password.isEmpty else {
  FileHandle.standardError.write(Data("usage: export-identity <name> <output>\n".utf8))
  exit(2)
}

func check(_ status: OSStatus, _ what: String) {
  guard status != errSecSuccess else { return }
  let reason = SecCopyErrorMessageString(status, nil) as String? ?? "\(status)"
  FileHandle.standardError.write(Data("\(what): \(reason)\n".utf8))
  exit(1)
}

var found: CFTypeRef?
let query: [CFString: Any] = [
  kSecClass: kSecClassIdentity, kSecMatchLimit: kSecMatchLimitAll, kSecReturnRef: true,
]
check(SecItemCopyMatching(query as CFDictionary, &found), "reading the keychain")

let matches = (found as! [SecIdentity]).filter { identity in
  var certificate: SecCertificate?
  var name: CFString?
  guard SecIdentityCopyCertificate(identity, &certificate) == errSecSuccess,
    let certificate, SecCertificateCopyCommonName(certificate, &name) == errSecSuccess
  else { return false }
  return name as String? == arguments[1]
}
guard matches.count == 1 else {
  FileHandle.standardError.write(Data("expected one identity, found \(matches.count)\n".utf8))
  exit(1)
}

var parameters = SecItemImportExportKeyParameters()
parameters.version = UInt32(SEC_KEY_IMPORT_EXPORT_PARAMS_VERSION)
let passphrase = Unmanaged.passRetained(password as CFString as AnyObject)
parameters.passphrase = passphrase
var data: CFData?
check(SecItemExport(matches[0], .formatPKCS12, [], &parameters, &data), "exporting")
let output = URL(fileURLWithPath: arguments[2])
try (data! as Data).write(to: output, options: .atomic)
