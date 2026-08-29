# CachySync – iOS App Skeleton

Dieser Ordner ist bewusst **kein** fertiges Xcode-Projekt (`.xcodeproj`
lässt sich nicht sinnvoll von Hand pflegen), sondern der Quellcode, den
du in ein neues Xcode-Projekt einhängst.

## Einrichten

1. Xcode → File → New → Project → **iOS → App**
   - Product Name: `CachySync`
   - Interface: SwiftUI
   - Language: Swift
   - Minimum Deployment: iOS 16
2. Den generierten `CachySyncApp.swift` sowie `ContentView.swift` im
   Xcode-Projekt löschen und stattdessen den kompletten Ordner
   `CachySync/` aus diesem Skeleton per Drag&Drop ins Projekt ziehen
   ("Copy items if needed" aktivieren).
3. In den Projekteinstellungen → **Signing & Capabilities**:
   - Capability **Access WiFi Information** hinzufügen (für lokale IP)
   - In `Info.plist` die Einträge aus `Info.plist.additions.md` ergänzen
     (Local-Network-Berechtigung + Bonjour-Service-Typ)
4. Bauen auf einem echten Gerät (Bonjour/Local-Network funktioniert im
   Simulator nur eingeschränkt).

## Struktur

```
CachySync/
├── CachySyncApp.swift          Einstiegspunkt
├── Models/
│   ├── ProtocolMessage.swift   Envelope + Payloads (siehe protocol/SPEC.md)
│   └── PeerDevice.swift        Repräsentiert ein gefundenes/gepairtes Gerät
├── Networking/
│   ├── LocalDiscoveryService.swift   Bonjour-Suche nach `_cachysync._tcp`
│   ├── SecureChannel.swift           X25519 + HKDF + AES-GCM (CryptoKit)
│   └── SyncConnection.swift          NWConnection + Framing + Dispatch
└── Views/
    ├── ContentView.swift        Geräteliste
    └── PairingView.swift        QR-Scan + Sicherheitscode-Bestätigung
```

## Bewusst nicht enthalten (nächste Ausbaustufe)

- Share Extension (eigenes Xcode-Target, kann Dateien/Links an die App
  übergeben) – siehe TODO in `docs/architecture.md`
- Notification Service Extension für den Remote/Relay-Modus
- Persistenter Trust-Store (aktuell nur In-Memory, analog zum
  Rust-Pendant müsste das in Keychain statt UserDefaults landen)
