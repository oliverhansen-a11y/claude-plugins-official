//! Speichert gepairte Geraete dauerhaft unter
//! `~/.config/cachy-sync/trusted_peers.json` (siehe SPEC.md Abschnitt 2, Schritt 5).

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustedPeer {
    pub id: String,
    pub name: String,
    /// Base64-kodierter X25519 Public Key des Peers.
    pub public_key: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TrustStore {
    peers: HashMap<String, TrustedPeer>,
}

impl TrustStore {
    fn path() -> Result<PathBuf> {
        Ok(config_dir()?.join("trusted_peers.json"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&data)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn add(&mut self, peer: TrustedPeer) {
        self.peers.insert(peer.id.clone(), peer);
    }

    pub fn get(&self, id: &str) -> Option<&TrustedPeer> {
        self.peers.get(id)
    }

    pub fn is_trusted(&self, id: &str) -> bool {
        self.peers.contains_key(id)
    }
}

/// Kleiner Ersatz fuer die `dirs`-Crate, um Abhaengigkeiten schlank zu halten.
pub fn config_dir() -> Result<PathBuf> {
    let base = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(xdg)
    } else {
        let home = std::env::var("HOME")?;
        PathBuf::from(home).join(".config")
    };
    Ok(base.join("cachy-sync"))
}
