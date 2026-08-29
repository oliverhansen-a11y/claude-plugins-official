//! Verschluesselter Kanal: X25519 ECDH + HKDF-SHA256 + AES-256-GCM.
//! Bewusst ohne Noise-Protocol-Framework, damit die exakt gleichen
//! Primitiven 1:1 mit CryptoKit auf iOS kompatibel sind.

use aes_gcm::aead::{Aead, KeyInit, OsRng as AeadOsRng, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use anyhow::{anyhow, Result};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

pub struct KeyPair {
    pub secret: StaticSecret,
    pub public: PublicKey,
}

impl KeyPair {
    pub fn generate() -> Self {
        let secret = StaticSecret::random_from_rng(rand::rngs::OsRng);
        let public = PublicKey::from(&secret);
        Self { secret, public }
    }
}

/// Leitet aus dem eigenen Secret und dem Public Key des Peers einen
/// 256-Bit Sitzungsschluessel ab (siehe protocol/SPEC.md, Abschnitt 2).
pub fn derive_session_key(my_secret: &StaticSecret, peer_public: &PublicKey) -> [u8; 32] {
    let shared = my_secret.diffie_hellman(peer_public);
    let hk = Hkdf::<Sha256>::new(None, shared.as_bytes());
    let mut key = [0u8; 32];
    hk.expand(b"cachysync-v1", &mut key)
        .expect("32 Bytes ist eine gueltige HKDF-Laenge");
    key
}

/// Kurzer, fuer Menschen vergleichbarer Sicherheitscode aus dem
/// abgeleiteten Schluessel (Pairing-Bestaetigung, siehe SPEC.md Schritt 4).
pub fn short_verification_code(session_key: &[u8; 32]) -> String {
    let code = u32::from_be_bytes([session_key[0], session_key[1], session_key[2], session_key[3]])
        % 1_000_000;
    format!("{code:06}")
}

#[derive(Clone)]
pub struct SecureChannel {
    cipher: Aes256Gcm,
}

impl SecureChannel {
    pub fn new(session_key: [u8; 32]) -> Self {
        let key = Key::<Aes256Gcm>::from_slice(&session_key);
        Self {
            cipher: Aes256Gcm::new(key),
        }
    }

    /// Verschluesselt `plaintext` und gibt `[nonce (12 Byte)] || ciphertext` zurueck.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let mut nonce_bytes = [0u8; 12];
        AeadOsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = self
            .cipher
            .encrypt(nonce, Payload::from(plaintext))
            .map_err(|e| anyhow!("Verschluesselung fehlgeschlagen: {e}"))?;

        let mut out = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        Ok(out)
    }

    /// Erwartet `[nonce (12 Byte)] || ciphertext`, siehe [`Self::encrypt`].
    pub fn decrypt(&self, framed: &[u8]) -> Result<Vec<u8>> {
        if framed.len() < 12 {
            return Err(anyhow!("Frame zu kurz fuer Nonce"));
        }
        let (nonce_bytes, ciphertext) = framed.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        self.cipher
            .decrypt(nonce, Payload::from(ciphertext))
            .map_err(|e| anyhow!("Entschluesselung fehlgeschlagen: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_and_roundtrip() {
        let a = KeyPair::generate();
        let b = KeyPair::generate();

        let key_a = derive_session_key(&a.secret, &b.public);
        let key_b = derive_session_key(&b.secret, &a.public);
        assert_eq!(key_a, key_b, "beide Seiten muessen denselben Schluessel ableiten");
        assert_eq!(
            short_verification_code(&key_a),
            short_verification_code(&key_b)
        );

        let channel_a = SecureChannel::new(key_a);
        let channel_b = SecureChannel::new(key_b);

        let msg = b"hallo vom cachy-sync-daemon";
        let framed = channel_a.encrypt(msg).unwrap();
        let decrypted = channel_b.decrypt(&framed).unwrap();
        assert_eq!(decrypted, msg);
    }
}
