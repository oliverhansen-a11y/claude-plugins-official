import Foundation
import CryptoKit

/// Swift-Gegenstück zu `daemon/src/crypto.rs`: X25519-ECDH + HKDF-SHA256 +
/// AES-256-GCM. CryptoKit bietet alle drei Primitiven nativ, siehe
/// protocol/SPEC.md Abschnitt 2+3.
enum SecureChannelError: Error {
    case frameTooShort
}

struct PairingKeyPair {
    let privateKey: Curve25519.KeyAgreement.PrivateKey
    var publicKeyData: Data { privateKey.publicKey.rawRepresentation }

    static func generate() -> PairingKeyPair {
        PairingKeyPair(privateKey: Curve25519.KeyAgreement.PrivateKey())
    }
}

enum SessionKeyDerivation {
    /// Muss bitidentisch zu `crypto::derive_session_key` in Rust sein:
    /// X25519 ECDH -> HKDF-SHA256 mit Info-String "cachysync-v1" -> 32 Byte.
    static func deriveSessionKey(
        myPrivateKey: Curve25519.KeyAgreement.PrivateKey,
        peerPublicKeyData: Data
    ) throws -> SymmetricKey {
        let peerPublicKey = try Curve25519.KeyAgreement.PublicKey(rawRepresentation: peerPublicKeyData)
        let sharedSecret = try myPrivateKey.sharedSecretFromKeyAgreement(with: peerPublicKey)

        return sharedSecret.hkdfDerivedSymmetricKey(
            using: SHA256.self,
            salt: Data(),
            sharedInfo: "cachysync-v1".data(using: .utf8)!,
            outputByteCount: 32
        )
    }

    /// Muss zu `crypto::short_verification_code` passen (erste 4 Bytes
    /// des Schlüssels als big-endian u32, modulo 1_000_000).
    static func shortVerificationCode(sessionKey: SymmetricKey) -> String {
        let bytes = sessionKey.withUnsafeBytes { Array($0) }
        let value = (UInt32(bytes[0]) << 24) | (UInt32(bytes[1]) << 16) | (UInt32(bytes[2]) << 8) | UInt32(bytes[3])
        return String(format: "%06d", value % 1_000_000)
    }
}

struct SecureChannel {
    private let key: SymmetricKey

    init(sessionKey: SymmetricKey) {
        self.key = sessionKey
    }

    /// Gibt `nonce (12 Byte) || ciphertext || tag` zurück – kompatibel zu
    /// `crypto::SecureChannel::encrypt` in Rust (AES.GCM.SealedBox mit
    /// combined-Repräsentation hat exakt dieses Layout).
    func encrypt(_ plaintext: Data) throws -> Data {
        let sealedBox = try AES.GCM.seal(plaintext, using: key)
        guard let combined = sealedBox.combined else {
            throw SecureChannelError.frameTooShort
        }
        return combined
    }

    func decrypt(_ framed: Data) throws -> Data {
        let sealedBox = try AES.GCM.SealedBox(combined: framed)
        return try AES.GCM.open(sealedBox, using: key)
    }
}
