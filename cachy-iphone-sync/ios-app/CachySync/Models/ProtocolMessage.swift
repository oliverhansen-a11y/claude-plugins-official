import Foundation

/// Entspricht der Rust-`Envelope` in `daemon/src/protocol.rs` /
/// `protocol/SPEC.md` – muss auf beiden Seiten synchron gehalten werden.
struct Envelope: Codable {
    let v: Int
    let id: UUID
    let type: String
    let ts: Int64
    let payload: JSONValue

    enum CodingKeys: String, CodingKey {
        case v, id, type, ts, payload
    }

    static func make(type: String, payload: JSONValue) -> Envelope {
        Envelope(v: 1, id: UUID(), type: type, ts: Int64(Date().timeIntervalSince1970), payload: payload)
    }
}

// MARK: - Payloads (siehe protocol/SPEC.md Abschnitt 4)

struct ClipboardUpdatePayload: Codable {
    let text: String
}

struct DeviceInfoPayload: Codable {
    let name: String
    let battery: Int?
}

struct FileOfferPayload: Codable {
    let transferId: String
    let name: String
    let size: Int64
    let mime: String
}

/// Minimaler, abhängigkeitsfreier JSON-Werttyp, damit `payload` beliebige
/// Nachrichtentypen tragen kann, ohne dass `Envelope` generisch werden muss.
enum JSONValue: Codable {
    case object([String: JSONValue])
    case string(String)
    case number(Double)
    case bool(Bool)
    case null

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if let dict = try? container.decode([String: JSONValue].self) {
            self = .object(dict)
        } else if let str = try? container.decode(String.self) {
            self = .string(str)
        } else if let num = try? container.decode(Double.self) {
            self = .number(num)
        } else if let bool = try? container.decode(Bool.self) {
            self = .bool(bool)
        } else {
            self = .null
        }
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .object(let dict): try container.encode(dict)
        case .string(let str): try container.encode(str)
        case .number(let num): try container.encode(num)
        case .bool(let bool): try container.encode(bool)
        case .null: try container.encodeNil()
        }
    }
}
