import Foundation
import Network
import CryptoKit

/// TCP-Verbindung zu einem CachyOS-Daemon: Handshake, Framing und
/// Envelope-Dispatch. Gegenstück zu `daemon/src/{pairing,transport}.rs`.
final class SyncConnection: ObservableObject {
    @Published private(set) var verificationCode: String?
    @Published private(set) var isConnected = false

    var onEnvelope: ((Envelope) -> Void)?

    private var connection: NWConnection?
    private var channel: SecureChannel?
    private let myKeys = PairingKeyPair.generate()

    func connect(to endpoint: NWEndpoint) {
        let connection = NWConnection(to: endpoint, using: .tcp)
        self.connection = connection

        connection.stateUpdateHandler = { [weak self] state in
            switch state {
            case .ready:
                self?.performHandshake()
            case .failed(let error):
                print("[SyncConnection] Verbindung fehlgeschlagen: \(error)")
                self?.isConnected = false
            default:
                break
            }
        }
        connection.start(queue: .main)
    }

    func disconnect() {
        connection?.cancel()
        connection = nil
        isConnected = false
        channel = nil
    }

    func send(type: String, payload: JSONValue) {
        guard let connection, let channel else { return }
        let envelope = Envelope.make(type: type, payload: payload)

        do {
            let plaintext = try JSONEncoder().encode(envelope)
            let framed = try channel.encrypt(plaintext)
            var lengthPrefix = UInt32(framed.count).bigEndian
            var packet = Data(bytes: &lengthPrefix, count: 4)
            packet.append(framed)

            connection.send(content: packet, completion: .contentProcessed { error in
                if let error { print("[SyncConnection] Senden fehlgeschlagen: \(error)") }
            })
        } catch {
            print("[SyncConnection] Envelope konnte nicht gesendet werden: \(error)")
        }
    }

    // MARK: - Handshake (SPEC.md Abschnitt 2)

    private func performHandshake() {
        guard let connection else { return }

        // eigenen Public Key senden
        connection.send(content: myKeys.publicKeyData, completion: .contentProcessed { _ in })

        // Public Key des Peers empfangen (32 Bytes, X25519)
        connection.receive(minimumIncompleteLength: 32, maximumLength: 32) { [weak self] data, _, _, error in
            guard let self, let data, error == nil else {
                print("[SyncConnection] Handshake fehlgeschlagen: \(String(describing: error))")
                return
            }

            do {
                let sessionKey = try SessionKeyDerivation.deriveSessionKey(
                    myPrivateKey: self.myKeys.privateKey,
                    peerPublicKeyData: data
                )
                self.channel = SecureChannel(sessionKey: sessionKey)
                self.verificationCode = SessionKeyDerivation.shortVerificationCode(sessionKey: sessionKey)
                self.isConnected = true
                self.receiveNextFrame()
            } catch {
                print("[SyncConnection] Schlüsselableitung fehlgeschlagen: \(error)")
            }
        }
    }

    // MARK: - Framing (SPEC.md Abschnitt 3)

    private func receiveNextFrame() {
        guard let connection else { return }

        connection.receive(minimumIncompleteLength: 4, maximumLength: 4) { [weak self] lengthData, _, _, error in
            guard let self, let lengthData, lengthData.count == 4, error == nil else { return }
            let length = lengthData.withUnsafeBytes { $0.load(as: UInt32.self).bigEndian }

            connection.receive(minimumIncompleteLength: Int(length), maximumLength: Int(length)) { frameData, _, _, error in
                defer { self.receiveNextFrame() }
                guard let frameData, error == nil, let channel = self.channel else { return }

                do {
                    let plaintext = try channel.decrypt(frameData)
                    let envelope = try JSONDecoder().decode(Envelope.self, from: plaintext)
                    DispatchQueue.main.async {
                        self.onEnvelope?(envelope)
                    }
                } catch {
                    print("[SyncConnection] Envelope konnte nicht verarbeitet werden: \(error)")
                }
            }
        }
    }
}
