//! Geraete-Erkennung im lokalen Netz per mDNS (`_cachysync._tcp.local.`).
//! Siehe protocol/SPEC.md Abschnitt 1.

use anyhow::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use tracing::{info, warn};

pub const SERVICE_TYPE: &str = "_cachysync._tcp.local.";

pub struct Discovery {
    daemon: ServiceDaemon,
}

#[derive(Debug, Clone)]
pub struct DiscoveredPeer {
    pub id: String,
    pub name: String,
    pub fingerprint: String,
    pub address: String,
    pub port: u16,
}

impl Discovery {
    pub fn new() -> Result<Self> {
        Ok(Self {
            daemon: ServiceDaemon::new()?,
        })
    }

    /// Macht diesen Rechner im lokalen Netz auffindbar.
    pub fn announce(
        &self,
        device_id: &str,
        display_name: &str,
        fingerprint: &str,
        port: u16,
    ) -> Result<()> {
        let host_name = format!("{device_id}.local.");
        let mut props = HashMap::new();
        props.insert("id".to_string(), device_id.to_string());
        props.insert("name".to_string(), display_name.to_string());
        props.insert("fp".to_string(), fingerprint.to_string());

        let service = ServiceInfo::new(
            SERVICE_TYPE,
            device_id,
            &host_name,
            "", // automatische IP-Ermittlung durch mdns-sd
            port,
            props,
        )?
        .enable_addr_auto();

        self.daemon.register(service)?;
        info!(%device_id, %port, "im lokalen Netz angemeldet");
        Ok(())
    }

    /// Blockiert nicht: gibt den Empfaenger fuer Discovery-Events zurueck,
    /// die im Aufrufer (z.B. in einer tokio-Task) verarbeitet werden koennen.
    pub fn browse(&self) -> Result<mdns_sd::Receiver<ServiceEvent>> {
        Ok(self.daemon.browse(SERVICE_TYPE)?)
    }

    pub fn parse_peer(event: &ServiceEvent) -> Option<DiscoveredPeer> {
        match event {
            ServiceEvent::ServiceResolved(info) => {
                let props = info.get_properties();
                let id = props.get_property_val_str("id")?.to_string();
                let name = props
                    .get_property_val_str("name")
                    .unwrap_or("Unbekanntes Geraet")
                    .to_string();
                let fingerprint = props.get_property_val_str("fp")?.to_string();
                let address = info.get_addresses().iter().next()?.to_string();
                let port = info.get_port();

                Some(DiscoveredPeer {
                    id,
                    name,
                    fingerprint,
                    address,
                    port,
                })
            }
            _ => {
                warn!(?event, "unbehandeltes Discovery-Event");
                None
            }
        }
    }
}
