use super::{Plugin, PluginOutbox};
use crate::protocol::Envelope;
use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;
use tracing::info;

/// Einfachstes Plugin: beantwortet "ping" mit "pong". Nuetzlich als
/// Vorlage fuer neue Plugins und zum manuellen Testen der Verbindung.
pub struct PingPlugin;

#[async_trait]
impl Plugin for PingPlugin {
    fn namespace(&self) -> &'static str {
        "ping"
    }

    async fn handle(&self, envelope: &Envelope, outbox: &PluginOutbox) -> Result<()> {
        if envelope.kind == "ping" {
            info!("Ping empfangen, sende Pong");
            outbox.send(Envelope::new("pong", json!({})))?;
        }
        Ok(())
    }
}
