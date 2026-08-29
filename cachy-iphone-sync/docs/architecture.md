# Architektur

Siehe auch `protocol/SPEC.md` für das genaue Nachrichtenformat.

## Überblick

```
CachyOS (Linux)                              iPhone
┌───────────────────────┐                    ┌───────────────────────┐
│ cachy-sync-daemon      │  mDNS Discovery    │ CachySync App          │
│  - discovery.rs        │ <----------------> │  - LocalDiscoveryService│
│  - pairing.rs          │  TCP + AES-GCM     │  - SyncConnection      │
│  - transport.rs        │ <----------------> │  - SecureChannel       │
│  - plugins/*           │                    │  - Views               │
└───────────────────────┘                    └───────────────────────┘
```

Beide Seiten benutzen exakt dieselben Krypto-Primitiven (X25519 + HKDF-SHA256
+ AES-256-GCM), einmal via `x25519-dalek`/`aes-gcm` in Rust, einmal nativ
über `CryptoKit` in Swift — dadurch ist kein gemeinsames Krypto-Framework
nötig, nur ein exakt gleiches Byte-Layout (siehe SPEC.md).

## Aktueller Stand dieses Skeletons

- **Daemon (Rust):** kompiliert (`cargo check` / `cargo test` grün),
  Discovery, Handshake, verschlüsseltes Framing und Clipboard-Plugin sind
  funktionsfähig implementiert. Datei-Transfer ist nur als Nachrichtentyp
  spezifiziert, aber noch nicht umgesetzt (`plugins/file_transfer.rs`).
- **iOS-App (Swift):** vollständige Quelldateien für Discovery, Handshake,
  Framing und zwei Views; muss in ein neu angelegtes Xcode-Projekt
  eingehängt werden (kein `.xcodeproj` im Skeleton, siehe `ios-app/README.md`).
  Nicht kompilierbar ohne Xcode/iOS-SDK, daher hier nicht automatisiert
  getestet — vor dem ersten Firmware-Test auf einem echten Gerät
  gegenprüfen.

## Offene Punkte / Roadmap

1. **Trust-Store vervollständigen:** Rust-Seite persistiert bereits nach
   `~/.config/cachy-sync/trusted_peers.json`; iOS-Seite braucht ein
   Pendant im Keychain (`Keychain Services`, nicht `UserDefaults` – dort
   liegen private Schlüssel).
2. **Peer-Verifikation bei erneuter Verbindung:** aktuell wird bei jedem
   Verbindungsaufbau ein neues Schlüsselpaar erzeugt (Perfect Forward
   Secrecy), aber der empfangene Public Key wird noch nicht gegen den
   gespeicherten Trust-Store-Eintrag geprüft (`pairing::verify_known_peer`
   existiert, wird aber noch nicht aufgerufen).
3. **Datei-/Foto-Transfer:** `file.offer` / `file.chunk` Handling auf
   beiden Seiten implementieren, inkl. Streaming auf Festplatte statt
   In-Memory-Puffer.
4. **Notifications spiegeln (Linux → iPhone):** benötigt einen
   APNs-Push-Zertifikat-Flow, daher zwingend an den Remote/Relay-Modus
   gekoppelt (siehe unten).
5. **Remote-Modus (unterschiedliche Netze):** WebSocket-Relay-Server, der
   nur Ciphertext weiterreicht, plus stille APNs-Push-Nachricht zum
   Aufwecken der iOS-App. Bewusst nicht Teil dieses Skeletons, um den
   MVP-Scope (gleiches WLAN) klein zu halten.
6. **Share Extension (iOS):** eigenes Xcode-Target, damit man aus anderen
   Apps heraus Dateien/Links direkt an CachyOS schicken kann.

## Bekannte Einschränkungen

- Kein echtes SMS-/iMessage-Mirroring möglich (Apple erlaubt keinen
  Zugriff auf fremde Notifications/Nachrichten).
- App-Store-Vertrieb ist riskant, sobald Hintergrund-Netzwerklogik
  ausgebaut wird – für den persönlichen Gebrauch eher TestFlight/Ad-hoc.
