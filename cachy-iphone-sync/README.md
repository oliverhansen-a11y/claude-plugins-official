# CachySync

Projekt-Skeleton für einen Ende-zu-Ende-verschlüsselten Datenaustausch
zwischen CachyOS und iPhone im selben lokalen Netz (Clipboard-Sync,
Ping, Grundgerüst für Datei-Transfer).

- **`daemon/`** – Rust-Daemon für CachyOS/Arch (kompiliert, getestet)
- **`ios-app/`** – Swift/SwiftUI-Quellcode für die iOS-App (zum Einhängen
  in ein neues Xcode-Projekt, siehe `ios-app/README.md`)
- **`protocol/SPEC.md`** – gemeinsame Nachrichten-/Verschlüsselungsspezifikation
- **`docs/architecture.md`** – Architekturüberblick, Stand & Roadmap

## Schnellstart (Linux-Daemon)

```bash
cd daemon
cargo run
```

Der Daemon meldet sich per mDNS als `_cachysync._tcp.local.` im lokalen
Netz an und wartet auf Port `52586` auf eingehende Verbindungen. Logs
über `RUST_LOG=info cargo run` sichtbar machen.

```bash
cargo test   # Handshake- und Verschlüsselungs-Roundtrip-Test
```

## iOS-App

Siehe `ios-app/README.md` – die Quelldateien sind fertig, müssen aber in
ein in Xcode neu angelegtes App-Projekt eingehängt werden, da ein
`.xcodeproj` nicht sinnvoll als Text-Skeleton gepflegt werden kann.

## Status

Dies ist ein **Skeleton**, kein fertiges Produkt: Clipboard-Sync und
Ping funktionieren Ende-zu-Ende, Datei-Transfer und Notification-Mirroring
sind als Nachrichtentypen spezifiziert, aber noch nicht implementiert.
Details und nächste Schritte in `docs/architecture.md`.
