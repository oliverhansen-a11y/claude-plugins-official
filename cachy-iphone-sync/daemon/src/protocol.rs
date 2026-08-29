//! Nachrichtenformat auf dem Draht. Siehe `protocol/SPEC.md` im Projekt-Root.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    pub v: u8,
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub ts: i64,
    pub payload: serde_json::Value,
}

impl Envelope {
    pub fn new(kind: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            v: 1,
            id: Uuid::new_v4(),
            kind: kind.into(),
            ts: chrono_now(),
            payload,
        }
    }
}

/// Minimaler Ersatz fuer eine `chrono`-Abhaengigkeit, nur fuer den Zeitstempel.
fn chrono_now() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub mod payloads {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize)]
    pub struct ClipboardUpdate {
        pub text: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct DeviceInfo {
        pub name: String,
        pub battery: Option<u8>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct FileOffer {
        #[serde(rename = "transferId")]
        pub transfer_id: String,
        pub name: String,
        pub size: u64,
        pub mime: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct FileChunk {
        #[serde(rename = "transferId")]
        pub transfer_id: String,
        pub seq: u32,
        pub data: String, // base64
    }
}
