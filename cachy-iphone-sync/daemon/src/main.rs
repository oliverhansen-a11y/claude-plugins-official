mod crypto;
mod discovery;
mod pairing;
mod plugins;
mod protocol;
mod transport;
mod trust_store;

use anyhow::Result;
use base64::Engine;
use crypto::KeyPair;
use plugins::{clipboard::ClipboardPlugin, file_transfer::FileTransferPlugin, ping::PingPlugin};
use plugins::{PluginOutbox, PluginRegistry};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{error, info};
use trust_store::TrustStore;
use uuid::Uuid;

const DEFAULT_PORT: u16 = 52586;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let device_id = load_or_create_device_id()?;
    let display_name = std::env::var("CACHYSYNC_NAME")
        .unwrap_or_else(|_| gethostname::gethostname().to_string_lossy().into_owned());

    let keys = KeyPair::generate();
    let fingerprint = fingerprint_of(&keys.public);

    info!(%device_id, %display_name, "cachy-sync-daemon startet");

    let discovery = discovery::Discovery::new()?;
    discovery.announce(&device_id, &display_name, &fingerprint, DEFAULT_PORT)?;

    let mut registry = PluginRegistry::new();
    registry.register(Box::new(PingPlugin));
    registry.register(Box::new(FileTransferPlugin));
    let clipboard_plugin = Arc::new(ClipboardPlugin::new());
    registry.register(Box::new(ClipboardPluginHandle(clipboard_plugin.clone())));
    let registry = Arc::new(registry);

    let _trust_store = TrustStore::load()?;

    let listener = TcpListener::bind(("0.0.0.0", DEFAULT_PORT)).await?;
    info!(port = DEFAULT_PORT, "warte auf Verbindungen");

    loop {
        let (socket, peer_addr) = listener.accept().await?;
        info!(%peer_addr, "eingehende Verbindung");

        let keys = KeyPair::generate(); // pro Verbindung frisch, siehe SPEC.md
        let registry = registry.clone();
        let clipboard_plugin = clipboard_plugin.clone();

        tokio::spawn(async move {
            if let Err(err) = handle_connection(socket, keys, registry, clipboard_plugin).await {
                error!(%peer_addr, %err, "Verbindung mit Fehler beendet");
            }
        });
    }
}

/// Kleiner Adapter, damit `Arc<ClipboardPlugin>` als `Box<dyn Plugin>`
/// registriert werden kann, waehrend derselbe Arc auch fuer das
/// Polling der lokalen Zwischenablage genutzt wird.
struct ClipboardPluginHandle(Arc<ClipboardPlugin>);

#[async_trait::async_trait]
impl plugins::Plugin for ClipboardPluginHandle {
    fn namespace(&self) -> &'static str {
        self.0.namespace()
    }

    async fn handle(
        &self,
        envelope: &protocol::Envelope,
        outbox: &PluginOutbox,
    ) -> Result<()> {
        self.0.handle(envelope, outbox).await
    }
}

async fn handle_connection(
    socket: tokio::net::TcpStream,
    keys: KeyPair,
    registry: Arc<PluginRegistry>,
    clipboard_plugin: Arc<ClipboardPlugin>,
) -> Result<()> {
    let (mut reader, mut writer) = socket.into_split();

    let handshake = pairing::perform_handshake(&mut reader, &mut writer, &keys).await?;
    info!(
        code = %handshake.verification_code,
        "Handshake abgeschlossen - Sicherheitscode auf beiden Geraeten vergleichen"
    );

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let outbox = PluginOutbox::new(tx);

    // Derselbe Sitzungsschluessel wird fuer beide Richtungen genutzt;
    // AES-GCM ist dafuer unproblematisch, da jede verschluesselte Nachricht
    // ihre eigene zufaellige Nonce bekommt (siehe `crypto::SecureChannel::encrypt`).
    let read_channel = handshake.channel;
    let write_channel = read_channel.clone();

    let outbox_for_clipboard = outbox.clone();
    tokio::spawn(async move {
        clipboard_plugin
            .poll_and_broadcast(&outbox_for_clipboard, std::time::Duration::from_millis(500))
            .await;
    });

    loop {
        tokio::select! {
            incoming = transport::read_envelope(&mut reader, &read_channel) => {
                let envelope = incoming?;
                registry.dispatch(&envelope, &outbox).await;
            }
            Some(outgoing) = rx.recv() => {
                transport::write_envelope(&mut writer, &write_channel, &outgoing).await?;
            }
        }
    }
}

fn fingerprint_of(public: &x25519_dalek::PublicKey) -> String {
    let hash = Sha256::digest(public.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(&hash[..12])
}

/// Persistiert die Geraete-ID unter `~/.config/cachy-sync/device_id`, damit
/// sie ueber Neustarts hinweg stabil bleibt (Discovery und Trust-Store
/// verwenden diese ID als Schluessel).
fn load_or_create_device_id() -> Result<String> {
    let path = trust_store::config_dir()?.join("device_id");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let id = existing.trim().to_string();
        if !id.is_empty() {
            return Ok(id);
        }
    }

    let id = Uuid::new_v4().to_string();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, &id)?;
    Ok(id)
}
