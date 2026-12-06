import CoreLocation
import SwiftUI

@MainActor
@Observable
final class LocationModel: NSObject, CLLocationManagerDelegate {
    var auth = "unknown"
    var fix = "Position: none"
    private let manager = CLLocationManager()

    override init() {
        super.init()
        manager.delegate = self
        auth = Self.name(manager.authorizationStatus)
    }

    func request() {
        if manager.authorizationStatus == .notDetermined {
            manager.requestWhenInUseAuthorization()
        }
        manager.requestLocation()
    }

    static func name(_ s: CLAuthorizationStatus) -> String {
        switch s {
        case .notDetermined: return "not determined"
        case .restricted: return "restricted"
        case .denied: return "denied"
        case .authorizedAlways: return "always"
        case .authorizedWhenInUse: return "when in use"
        @unknown default: return "other"
        }
    }

    nonisolated func locationManagerDidChangeAuthorization(_ m: CLLocationManager) {
        let s = m.authorizationStatus
        Task { @MainActor in
            self.auth = Self.name(s)
            if s == .authorizedWhenInUse || s == .authorizedAlways { self.manager.requestLocation() }
        }
    }

    nonisolated func locationManager(_ m: CLLocationManager, didUpdateLocations locs: [CLLocation]) {
        guard let c = locs.last?.coordinate else { return }
        let text = String(format: "Lat %.4f, Lon %.4f", c.latitude, c.longitude)
        Task { @MainActor in self.fix = text }
    }

    nonisolated func locationManager(_ m: CLLocationManager, didFailWithError error: Error) {
        let text = "Location error: \(error.localizedDescription)"
        Task { @MainActor in self.fix = text }
    }
}

struct LocationScreen: View {
    @State private var model = LocationModel()

    var body: some View {
        Form {
            Text("Authorization: \(model.auth)")
            Text(model.fix)
            Button("Get location") { model.request() }
        }
        .navigationTitle("Location")
    }
}
