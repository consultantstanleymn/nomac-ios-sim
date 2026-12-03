import SwiftUI
import UIKit

struct ContentView: View {
    var body: some View {
        ZStack {
            LinearGradient(colors: [.indigo, .teal, .mint], startPoint: .topLeading, endPoint: .bottomTrailing)
                .ignoresSafeArea()
            VStack(spacing: 16) {
                Text("iOS \(UIDevice.current.systemVersion)")
                    .font(.system(size: 44, weight: .bold, design: .rounded))
                Text("Built on Linux with the iOS 27 SDK")
                    .font(.headline)
                Text("SwiftUI + Liquid Glass, no Mac")
                    .font(.subheadline)
                Button("Liquid Glass button") {}
                    .buttonStyle(.glassProminent)
            }
            .padding(28)
            .glassEffect(.regular, in: .rect(cornerRadius: 32))
        }
    }
}
