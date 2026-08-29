# CachySync Protokoll v1

Gemeinsame Spezifikation für Linux-Daemon und iOS-App. Bewusst auf
Primitiven aufgebaut, die es sowohl in Rust (`x25519-dalek`, `hkdf`,
`aes-gcm`) als auch nativ in Swift (`CryptoKit`) gibt — keine
Custom-Kryptografie, kein Noise-Protocol-Port nötig.

## 1. Discovery (lokales Netz)

- mDNS-Service-Typ: `_cachysync._tcp.local.`
- TXT-Record-Felder:
  - `id` – zufällige, stabile Geräte-ID (UUIDv4)
  - `name` – Anzeigename ("Olivers CachyOS")
  - `fp` – Fingerprint des öffentlichen X25519-Schlüssels (SHA-256, Base64, erste 12 Bytes)
- Port: frei wählbar, Default `52586`

## 2. Pairing (Trust-on-First-Use)

1. Gerät A generiert ein X25519-Schlüsselpaar und zeigt einen QR-Code:
   `cachysync://pair?id=<uuid>&pk=<base64-pubkey>&addr=<ip>&port=<port>`
2. Gerät B scannt den Code, generiert selbst ein Schlüsselpaar und
   verbindet sich zu A.
3. Beide berechnen das Shared Secret per X25519-ECDH und leiten daraus
   mit HKDF-SHA256 (Info-String `"cachysync-v1"`) einen 256-Bit
   Sitzungsschlüssel ab.
4. Beide Seiten zeigen einen kurzen **Sicherheitscode** (6-stellig,
   aus den ersten Bytes des Shared Secret abgeleitet) an. Nutzer
   bestätigt manuell, dass beide Codes übereinstimmen (schützt vor
   MITM bei der Discovery).
5. Nach Bestätigung wird der Peer (ID + Public Key + abgeleiteter
   Langzeit-Schlüssel) im lokalen Trust-Store gespeichert.

## 3. Transport-Framing

Jede Nachricht auf dem TCP-Stream:

```
[4 Bytes big-endian: Länge des Rests][12 Bytes Nonce][AES-256-GCM-Ciphertext]
```

Der Klartext im Ciphertext ist eine JSON-Envelope (UTF-8):

```json
{
  "v": 1,
  "id": "a1b2c3d4-...",
  "type": "clipboard.update",
  "ts": 1735500000,
  "payload": { "...": "..." }
}
```

## 4. Nachrichtentypen (v1)

| type | Richtung | payload |
|---|---|---|
| `ping` | beide | `{}` |
| `pong` | beide | `{}` |
| `device.info` | beide | `{ "battery": 87, "name": "..." }` |
| `clipboard.update` | beide | `{ "text": "..." }` |
| `file.offer` | beide | `{ "transferId": "...", "name": "...", "size": 12345, "mime": "..." }` |
| `file.accept` / `file.reject` | beide | `{ "transferId": "..." }` |
| `file.chunk` | beide | `{ "transferId": "...", "seq": 0, "data": "<base64>" }` |
| `file.complete` | beide | `{ "transferId": "..." }` |

Neue Fähigkeiten werden als neue `type`-Werte ergänzt — Handler, die
einen Typ nicht kennen, ignorieren die Nachricht (Forward-Kompatibilität).

## 5. Remote-Modus (später, optional)

Für Geräte in unterschiedlichen Netzen: gleiche Envelope-Verschlüsselung,
aber Transport über einen zustandslosen WebSocket-Relay, der nur
Ciphertext weiterreicht. Zusätzlich weckt eine stille APNs-Push-Nachricht
die iOS-App, damit sie die WebSocket-Verbindung kurz öffnet. Nicht Teil
dieses Skeletons (siehe `docs/architecture.md`, Abschnitt "Roadmap").
