import SwiftUI

@main
struct CachySyncApp: App {
    @StateObject private var discovery = LocalDiscoveryService()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(discovery)
                .onAppear { discovery.start() }
                .onDisappear { discovery.stop() }
        }
    }
}
