import Foundation

/// State of the vault, as the core reports it.
enum VaultState: String, Decodable, Sendable {
    case absent
    case locked
    case unlocked
}

/// The first screen's facts: the vault, Face ID / Touch ID, the delays of the vault.
struct VaultStatus: Decodable, Equatable, Sendable {
    var state: VaultState
    /// Face ID / Touch ID is enrolled and usable.
    var biometrics: Bool
    /// The core can enrol it on this device.
    var canEnrolBiometrics: Bool
    /// Clipboard clearing delay, seconds.
    var clipboardClearS: Int
    /// Automatic lock delay, seconds.
    var autoLockS: Int
    /// A server is joined: shared lockers are synchronised.
    var joined: Bool
    /// Local name of the active vault; `nil` before a vault is registered.
    var alias: String?
    /// How many vaults are registered.
    var vaults: Int
}

/// A registered vault (ADR 0085). Its name is no secret: it is readable while locked.
struct VaultInfo: Decodable, Identifiable, Equatable, Sendable {
    var id: String
    var alias: String
    var `default`: Bool
    var active: Bool
    /// `locked` or `unlocked`.
    var state: String

    var isOpen: Bool { state == "unlocked" }
}

/// A secret of the list: index data only, never the password.
struct SecretEntry: Decodable, Identifiable, Hashable, Sendable {
    var locker: String
    var id: String
    var title: String
    var username: String?
    var hosts: [String]
    var favorite: Bool
}

/// What a search found; `suggested` when nothing matches exactly.
struct SearchResult: Decodable, Equatable, Sendable {
    var entries: [SecretEntry]
    var suggested: Bool
}

/// The fields the interface may read.
enum SecretField: String, Sendable {
    case username
    case password
    case notes
}

/// A TOTP code and its time window.
struct TotpCode: Decodable, Equatable, Sendable {
    var code: String
    var secondsLeft: Int
    var period: Int
}

/// The identifiers of a created secret.
struct CreatedSecret: Decodable, Equatable, Sendable {
    var locker: String
    var id: String
}

/// A login being written. The interface clears it once sent.
struct LoginDraft: Equatable, Sendable {
    var title = ""
    var username = ""
    var password = ""
    var url = ""
    var notes = ""
}

/// A refusal of the core or of the bridge: a stable code and a French message.
struct CoreError: Error, Equatable, Sendable, Decodable {
    var code: String
    var message: String
    var retryAfterS: Int?

    static let undecodable = CoreError(
        code: "protocol", message: "Réponse du noyau illisible.", retryAfterS: nil)
}

/// A reply without content.
struct Nothing: Decodable, Equatable, Sendable {}
