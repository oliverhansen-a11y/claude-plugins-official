import SwiftUI

struct ContentView: View {
    @EnvironmentObject private var discovery: LocalDiscoveryService
    @State private var selectedPeer: PeerDevice?

    var body: some View {
        NavigationStack {
            List(discovery.discoveredPeers) { peer in
                Button {
                    selectedPeer = peer
                } label: {
                    VStack(alignment: .leading) {
                        Text(peer.name).font(.headline)
                        Text(peer.fingerprint).font(.caption).foregroundStyle(.secondary)
                    }
                }
            }
            .overlay {
                if discovery.discoveredPeers.isEmpty {
                    ContentUnavailableView(
                        "Kein Gerät gefunden",
                        systemImage: "wifi.exclamationmark",
                        description: Text("Stelle sicher, dass cachy-sync-daemon auf deinem CachyOS-Rechner läuft und beide Geräte im selben WLAN sind.")
                    )
                }
            }
            .navigationTitle("CachySync")
            .sheet(item: $selectedPeer) { peer in
                PairingView(peer: peer)
            }
        }
    }
}
