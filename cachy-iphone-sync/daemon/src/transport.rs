//! Laengenpraefigierte Frames ueber TCP, siehe SPEC.md Abschnitt 3:
//! `[4 Bytes Laenge][12 Bytes Nonce][AES-256-GCM-Ciphertext]`.
//! Nonce + Ciphertext zusammen sind das, was [`crate::crypto::SecureChannel`]
//! ver-/entschluesselt; dieses Modul kuemmert sich nur um das Laengenpraefix.

use crate::crypto::SecureChannel;
use crate::protocol::Envelope;
use anyhow::{anyhow, Result};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

const MAX_FRAME_LEN: u32 = 32 * 1024 * 1024; // 32 MiB, grosszuegig fuer Dateichunks

pub async fn write_envelope(
    writer: &mut OwnedWriteHalf,
    channel: &SecureChannel,
    envelope: &Envelope,
) -> Result<()> {
    let plaintext = serde_json::to_vec(envelope)?;
    let framed = channel.encrypt(&plaintext)?;
    let len = framed.len() as u32;
    writer.write_all(&len.to_be_bytes()).await?;
    writer.write_all(&framed).await?;
    Ok(())
}

pub async fn read_envelope(
    reader: &mut OwnedReadHalf,
    channel: &SecureChannel,
) -> Result<Envelope> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf);
    if len == 0 || len > MAX_FRAME_LEN {
        return Err(anyhow!("ungueltige Frame-Laenge: {len}"));
    }

    let mut framed = vec![0u8; len as usize];
    reader.read_exact(&mut framed).await?;

    let plaintext = channel.decrypt(&framed)?;
    Ok(serde_json::from_slice(&plaintext)?)
}
