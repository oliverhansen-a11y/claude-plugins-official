use super::{Plugin, PluginOutbox};
use crate::protocol::Envelope;
use anyhow::Result;
use async_trait::async_trait;
use tracing::info;

/// Platzhalter fuer Datei-/Foto-Transfer (siehe SPEC.md: `file.offer`,
/// `file.accept`, `file.chunk`, `file.complete`).
///
/// TODO fuer die naechste Ausbaustufe:
/// - `file.offer` annehmen/ablehnen (z.B. per Desktop-Notification-Aktion)
/// - eingehende `file.chunk`-Nachrichten in eine temporaere Datei streamen
///   (nicht komplett im Speicher puffern)
/// - fertige Datei nach `~/Downloads/CachySync/` verschieben
/// - Fortschritt ueber zusaetzliche Envelopes an die UI melden
pub struct FileTransferPlugin;

#[async_trait]
impl Plugin for FileTransferPlugin {
    fn namespace(&self) -> &'static str {
        "file"
    }

    async fn handle(&self, envelope: &Envelope, _outbox: &PluginOutbox) -> Result<()> {
        info!(kind = %envelope.kind, "Datei-Transfer-Nachricht empfangen (noch nicht implementiert)");
        Ok(())
    }
}
