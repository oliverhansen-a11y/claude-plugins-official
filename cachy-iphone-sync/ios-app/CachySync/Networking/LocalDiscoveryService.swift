import Foundation
import Network

/// Sucht per Bonjour nach `_cachysync._tcp` Diensten im lokalen Netz.
/// Gegenstück zu `daemon/src/discovery.rs` auf der Linux-Seite.
final class LocalDiscoveryService: ObservableObject {
    @Published private(set) var discoveredPeers: [PeerDevice] = []

    private var browser: NWBrowser?
    private var resolvedEndpoints: [String: NWEndpoint] = [:]

    func start() {
        let parameters = NWParameters()
        parameters.includePeerToPeer = true

        let browser = NWBrowser(for: .bonjour(type: "_cachysync._tcp", domain: nil), using: parameters)
        browser.stateUpdateHandler = { state in
            if case .failed(let error) = state {
                print("[Discovery] Browser fehlgeschlagen: \(error)")
            }
        }
        browser.browseResultsChangedHandler = { [weak self] results, _ in
            self?.handleResults(results)
        }
        browser.start(queue: .main)
        self.browser = browser
    }

    func stop() {
        browser?.cancel()
        browser = nil
    }

    /// Löst ein gefundenes Gerät zu einer verbindbaren `NWEndpoint` auf,
    /// z.B. bevor `SyncConnection` eine TCP-Verbindung aufbaut.
    func endpoint(for peerID: String) -> NWEndpoint? {
        resolvedEndpoints[peerID]
    }

    private func handleResults(_ results: Set<NWBrowser.Result>) {
        var peers: [PeerDevice] = []

        for result in results {
            guard case let .service(name: _, type: _, domain: _, interface: _) = result.endpoint else {
                continue
            }
            guard case let .bonjour(txtRecord) = result.metadata else {
                continue
            }

            guard let id = txtRecord.getEntry(for: "id").flatMap(stringValue),
                  let fingerprint = txtRecord.getEntry(for: "fp").flatMap(stringValue) else {
                continue
            }
            let name = txtRecord.getEntry(for: "name").flatMap(stringValue) ?? "Unbekanntes Gerät"

            resolvedEndpoints[id] = result.endpoint
            peers.append(PeerDevice(id: id, name: name, fingerprint: fingerprint))
        }

        discoveredPeers = peers
    }

    private func stringValue(_ entry: NWTXTRecord.Entry) -> String? {
        if case let .string(value) = entry {
            return value
        }
        return nil
    }
}
