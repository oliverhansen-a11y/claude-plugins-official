import SwiftUI

/// Baut die Verbindung zu einem gewählten Peer auf und zeigt den
/// Sicherheitscode zur manuellen Bestätigung (SPEC.md Abschnitt 2, Schritt 4).
///
/// TODO: QR-Scan als Alternative zur Bonjour-Auswahl ergänzen (z.B. mit
/// `AVCaptureSession`), für den Fall, dass beide Geräte nicht im selben
/// Subnetz sind oder Bonjour im Netzwerk blockiert ist.
struct PairingView: View {
    let peer: PeerDevice

    @EnvironmentObject private var discovery: LocalDiscoveryService
    @StateObject private var connection = SyncConnection()
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(spacing: 24) {
            Text(peer.name).font(.title2).bold()

            if let code = connection.verificationCode {
                VStack(spacing: 8) {
                    Text("Sicherheitscode vergleichen").font(.subheadline)
                    Text(code)
                        .font(.system(.largeTitle, design: .monospaced))
                        .bold()
                    Text("Stimmt dieser Code mit dem auf deinem CachyOS-Rechner überein?")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                }

                HStack {
                    Button("Ablehnen", role: .destructive) {
                        connection.disconnect()
                        dismiss()
                    }
                    Button("Bestätigen") {
                        // TODO: Peer inkl. Public Key im Keychain-Trust-Store speichern
                        dismiss()
                    }
                    .buttonStyle(.borderedProminent)
                }
            } else {
                ProgressView("Verbinde...")
            }
        }
        .padding()
        .onAppear {
            if let endpoint = discovery.endpoint(for: peer.id) {
                connection.connect(to: endpoint)
            }
        }
        .onDisappear {
            if connection.verificationCode == nil {
                connection.disconnect()
            }
        }
    }
}
