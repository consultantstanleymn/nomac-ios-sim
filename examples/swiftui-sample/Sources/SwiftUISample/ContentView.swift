import AVFoundation
import SwiftUI
import UIKit

/// Screens the sample can show. A deep link `sample://detail/N` opens the list, then item N.
enum Route: Hashable {
    case form
    case list
    case detail(Int)
    case keychain
    case location
}

/// Parse `sample://detail/N`. Returns nil for any other URL.
func route(for url: URL) -> [Route]? {
    guard url.scheme == "sample", url.host == "detail", let n = Int(url.lastPathComponent), (1...60).contains(n) else {
        return nil
    }
    return [.list, .detail(n)]
}

struct ContentView: View {
    @State private var path: [Route] = []
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        NavigationStack(path: $path) {
            List {
                Section {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("iOS \(UIDevice.current.systemVersion)")
                            .font(.system(size: 34, weight: .bold, design: .rounded))
                        Text(Greeting.text)
                            .font(.headline)
                        Button("Liquid Glass button") {}
                            .buttonStyle(.glassProminent)
                    }
                    .padding(.vertical, 8)
                }
                Section("Screens") {
                    NavigationLink("Form", value: Route.form)
                    NavigationLink("List", value: Route.list)
                    NavigationLink("Keychain", value: Route.keychain)
                    NavigationLink("Location", value: Route.location)
                }
                Section("Device") {
                    Text("Appearance: \(scheme == .dark ? "Dark" : "Light")")
                    Text("Language: \(Greeting.language)")
                    Text("Camera: \(AVCaptureDevice.default(for: .video) == nil ? "none" : "present")")
                }
            }
            .navigationTitle("Sample")
            .navigationDestination(for: Route.self) { r in
                switch r {
                case .form: FormScreen()
                case .list: ListScreen()
                case .detail(let n): DetailScreen(n: n)
                case .keychain: KeychainScreen()
                case .location: LocationScreen()
                }
            }
        }
        .onOpenURL { url in
            if let p = route(for: url) { path = p }
        }
    }
}

/// A small greeting in the first preferred language (English or French).
enum Greeting {
    static var language: String {
        let first = Locale.preferredLanguages.first ?? "en"
        return String(first.prefix(2))
    }
    static var text: String {
        language == "fr" ? "Bonjour depuis Linux" : "Hello from Linux"
    }
}

struct FormScreen: View {
    @State private var name = ""
    @State private var email = ""
    @State private var status = ""

    var body: some View {
        Form {
            TextField("Name", text: $name)
                .textContentType(.name)
            TextField("Email", text: $email)
                .keyboardType(.emailAddress)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
            Button("Save") {
                if name.isEmpty || !email.contains("@") {
                    status = "Name and a valid email are required"
                } else {
                    status = "Saved"
                }
            }
            if !status.isEmpty {
                Text(status)
            }
        }
        .navigationTitle("Form")
    }
}

struct ListScreen: View {
    var body: some View {
        List(1...60, id: \.self) { n in
            NavigationLink("Item \(n)", value: Route.detail(n))
        }
        .navigationTitle("List")
    }
}

struct DetailScreen: View {
    let n: Int
    var body: some View {
        VStack(spacing: 12) {
            Text("Detail of Item \(n)")
                .font(.title)
            Text("This screen shows one item of 60.")
        }
        .navigationTitle("Item \(n)")
    }
}
