use super::{Plugin, PluginOutbox};
use crate::protocol::{payloads::ClipboardUpdate, Envelope};
use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;
use std::sync::Mutex;
use std::time::Duration;
use tracing::{debug, info, warn};

/// Synchronisiert die System-Zwischenablage in beide Richtungen.
///
/// `poll_and_broadcast` sollte in einer eigenen Tokio-Task in kurzen
/// Intervallen aufgerufen werden (Linux-Clipboard-APIs bieten kein
/// zuverlaessiges Change-Notify ueber Wayland-Compositor-Grenzen hinweg,
/// daher Polling als kleinster gemeinsamer Nenner).
pub struct ClipboardPlugin {
    last_seen: Mutex<Option<String>>,
}

impl ClipboardPlugin {
    pub fn new() -> Self {
        Self {
            last_seen: Mutex::new(None),
        }
    }

    /// In einer Schleife (z.B. alle 500ms) aufrufen. Erkennt lokale
    /// Aenderungen und verschickt sie an den verbundenen Peer.
    pub async fn poll_and_broadcast(&self, outbox: &PluginOutbox, interval: Duration) {
        let mut ticker = tokio::time::interval(interval);
        loop {
            ticker.tick().await;
            match self.read_clipboard() {
                Ok(Some(text)) => {
                    let mut last = self.last_seen.lock().unwrap();
                    if last.as_deref() != Some(text.as_str()) {
                        *last = Some(text.clone());
                        drop(last);
                        debug!("lokale Zwischenablage geaendert, sende Update");
                        let _ = outbox.send(Envelope::new(
                            "clipboard.update",
                            json!(ClipboardUpdate { text }),
                        ));
                    }
                }
                Ok(None) => {}
                Err(err) => warn!(%err, "Zwischenablage konnte nicht gelesen werden"),
            }
        }
    }

    fn read_clipboard(&self) -> Result<Option<String>> {
        let mut clipboard = arboard::Clipboard::new()?;
        match clipboard.get_text() {
            Ok(text) => Ok(Some(text)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }
}

impl Default for ClipboardPlugin {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Plugin for ClipboardPlugin {
    fn namespace(&self) -> &'static str {
        "clipboard"
    }

    async fn handle(&self, envelope: &Envelope, _outbox: &PluginOutbox) -> Result<()> {
        if envelope.kind == "clipboard.update" {
            let update: ClipboardUpdate = serde_json::from_value(envelope.payload.clone())?;
            *self.last_seen.lock().unwrap() = Some(update.text.clone());
            let mut clipboard = arboard::Clipboard::new()?;
            clipboard.set_text(update.text)?;
            info!("Zwischenablage vom Peer uebernommen");
        }
        Ok(())
    }
}
