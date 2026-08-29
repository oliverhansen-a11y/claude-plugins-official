//! Handshake beim Verbindungsaufbau (SPEC.md Abschnitt 2).
//!
//! Vereinfachung fuer dieses Skeleton: der Public-Key-Austausch selbst
//! laeuft unverschluesselt ueber den Socket (wie bei SSH "trust on first
//! connect"). Die eigentliche Absicherung gegen Man-in-the-middle ist der
//! Sicherheitscode, den der Nutzer auf beiden Geraeten manuell vergleicht,
//! bevor der Peer im Trust-Store landet. Fuer bereits gepairte Peers kann
//! zusaetzlich der gespeicherte Public Key gegengeprueft werden.

use crate::crypto::{derive_session_key, short_verification_code, KeyPair, SecureChannel};
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use x25519_dalek::PublicKey;

pub struct HandshakeResult {
    pub channel: SecureChannel,
    pub peer_public_key_b64: String,
    pub verification_code: String,
}

pub async fn perform_handshake(
    reader: &mut OwnedReadHalf,
    writer: &mut OwnedWriteHalf,
    my_keys: &KeyPair,
) -> Result<HandshakeResult> {
    // eigenen Public Key senden
    writer.write_all(my_keys.public.as_bytes()).await?;

    // Public Key des Peers empfangen
    let mut peer_key_bytes = [0u8; 32];
    reader.read_exact(&mut peer_key_bytes).await?;
    let peer_public = PublicKey::from(peer_key_bytes);

    let session_key = derive_session_key(&my_keys.secret, &peer_public);
    let verification_code = short_verification_code(&session_key);

    Ok(HandshakeResult {
        channel: SecureChannel::new(session_key),
        peer_public_key_b64: STANDARD.encode(peer_key_bytes),
        verification_code,
    })
}

/// Prueft bei einem bereits gepairten Peer, dass der bei der Verbindung
/// praesentierte Public Key mit dem gespeicherten uebereinstimmt.
pub fn verify_known_peer(stored_public_key_b64: &str, seen_public_key_b64: &str) -> Result<()> {
    if stored_public_key_b64 != seen_public_key_b64 {
        return Err(anyhow!(
            "Public Key des Peers stimmt nicht mit dem gespeicherten Trust-Store-Eintrag ueberein"
        ));
    }
    Ok(())
}
