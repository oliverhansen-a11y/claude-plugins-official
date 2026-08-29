import Foundation

/// Ein im lokalen Netz gefundenes oder bereits gepairtes Gerät.
struct PeerDevice: Identifiable, Hashable {
    let id: String            // stabile Geräte-ID aus dem mDNS TXT-Record ("id")
    let name: String
    let fingerprint: String   // Public-Key-Fingerprint ("fp"), siehe SPEC.md
    var isPaired: Bool = false
}
