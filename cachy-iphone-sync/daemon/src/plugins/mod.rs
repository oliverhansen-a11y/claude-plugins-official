//! Plugin-Architektur analog zu KDE Connect: jede Faehigkeit (Clipboard,
//! Ping, Datei-Transfer, ...) ist ein austauschbares Modul, das auf
//! bestimmte Envelope-`type`-Werte reagiert.

pub mod clipboard;
pub mod file_transfer;
pub mod ping;

use crate::protocol::Envelope;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait Plugin: Send + Sync {
    /// Envelope-`type`-Praefix, fuer den dieses Plugin zustaendig ist,
    /// z.B. "clipboard" fuer "clipboard.update".
    fn namespace(&self) -> &'static str;

    /// Wird fuer jede eingehende Nachricht aufgerufen, deren `type` mit
    /// `namespace()` beginnt.
    async fn handle(&self, envelope: &Envelope, outbox: &PluginOutbox) -> Result<()>;
}

/// Kanal, ueber den ein Plugin ausgehende Nachrichten an den verbundenen
/// Peer zurueckschicken kann (z.B. eine Antwort auf "ping").
#[derive(Clone)]
pub struct PluginOutbox {
    sender: tokio::sync::mpsc::UnboundedSender<Envelope>,
}

impl PluginOutbox {
    pub fn new(sender: tokio::sync::mpsc::UnboundedSender<Envelope>) -> Self {
        Self { sender }
    }

    pub fn send(&self, envelope: Envelope) -> Result<()> {
        self.sender.send(envelope)?;
        Ok(())
    }
}

pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self { plugins: Vec::new() }
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub async fn dispatch(&self, envelope: &Envelope, outbox: &PluginOutbox) {
        for plugin in &self.plugins {
            if envelope.kind.starts_with(plugin.namespace()) {
                if let Err(err) = plugin.handle(envelope, outbox).await {
                    tracing::warn!(plugin = plugin.namespace(), %err, "Plugin-Fehler");
                }
            }
        }
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
