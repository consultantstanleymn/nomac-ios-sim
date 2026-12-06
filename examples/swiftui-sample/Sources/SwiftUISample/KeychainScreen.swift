import Security
import SwiftUI

/// Save and read one generic password item. Shows the OSStatus when a call fails.
enum Vault {
    static let service = "com.example.SwiftUISample"
    static let account = "sample"

    static func save(_ value: String) -> OSStatus {
        let base: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        SecItemDelete(base as CFDictionary)
        var add = base
        add[kSecValueData as String] = Data(value.utf8)
        return SecItemAdd(add as CFDictionary, nil)
    }

    static func read() -> (OSStatus, String?) {
        let q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        var out: CFTypeRef?
        let st = SecItemCopyMatching(q as CFDictionary, &out)
        guard st == errSecSuccess, let d = out as? Data else { return (st, nil) }
        return (st, String(decoding: d, as: UTF8.self))
    }
}

struct KeychainScreen: View {
    @State private var secret = ""
    @State private var status = ""
    @State private var stored = "Stored: none"

    var body: some View {
        Form {
            TextField("Secret", text: $secret)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
            Button("Save secret") {
                let st = Vault.save(secret)
                status = st == errSecSuccess ? "Keychain: saved" : "Keychain error \(st)"
                load()
            }
            Button("Read secret") { load() }
            if !status.isEmpty { Text(status) }
            Text(stored)
        }
        .navigationTitle("Keychain")
        .onAppear { load() }
    }

    private func load() {
        let (st, v) = Vault.read()
        if let v {
            stored = "Stored: \(v)"
        } else if st == errSecItemNotFound {
            stored = "Stored: none"
        } else {
            stored = "Read error \(st)"
        }
    }
}
