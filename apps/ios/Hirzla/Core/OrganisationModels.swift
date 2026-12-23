import Foundation

// What the « Organisation » screen reads (ADR 0086, `hirzla_screens::org::screen`): the names
// of the rules, their values and the form come from Rust, in French.

/// Kind of an account (ADR 0086 § 1).
enum AccountKind: String, Decodable, CaseIterable, Identifiable, Sendable {
    case `internal`
    case contractor
    case machine
    /// A kind of a later version: shown, never sent.
    case unknown

    var id: String { rawValue }

    /// The kinds an owner may give.
    static let offered: [AccountKind] = [.internal, .contractor, .machine]

    var name: String {
        switch self {
        case .internal: "Interne"
        case .contractor: "Prestataire"
        case .machine: "Machine"
        case .unknown: "Inconnu"
        }
    }
}

/// A rule in plain words; `local` is the setting of this vault it replaces, if any.
struct RuleLine: Decodable, Equatable, Identifiable, Sendable {
    /// Keys of the rules whose setting is shown on this iPhone (ADR 0086 § 3).
    static let autoLock = 1
    static let clipboard = 5

    var key: Int
    var name: String
    var value: String
    var local: String?

    var id: Int { key }
}

/// The rules of one account kind.
struct KindLines: Decodable, Equatable, Identifiable, Sendable {
    var name: String
    var rules: [RuleLine]

    var id: String { name }
}

struct PolicyLocker: Decodable, Equatable, Sendable {
    var id: String
    var fingerprint: String
    var verified: Bool
}

/// What the policy changes in the settings.
struct OrgLimits: Decodable, Equatable, Sendable {
    /// Unlock methods permitted, by their number; `nil`: all.
    var methods: [Int]?
    /// Rules whose local setting is brought down.
    var forced: [Int]

    /// Face ID / Touch ID on an iPhone (`KIND_IOS_KEYCHAIN`).
    static let biometrics = 9

    var allowBiometrics: Bool { methods?.contains(Self.biometrics) ?? true }
}

/// This account and what applies to it.
struct OrgOverview: Decodable, Equatable, Sendable {
    var kind: AccountKind
    var kindName: String
    var notAfterMs: Int?
    var locker: PolicyLocker?
    var received: Bool
    var rules: [RuleLine]
    var notApplied: String?
    var alerts: [String]
    var limits: OrgLimits
    /// The member owns the policy locker: they manage the accounts and the policy.
    var owner: Bool
}

struct OrgAccount: Decodable, Equatable, Identifiable, Sendable {
    var member: String
    var name: String?
    var fingerprint: String?
    var me: Bool
    var kind: AccountKind
    var kindName: String
    var notAfterMs: Int?
    var published: Bool
    var expired: Bool
    /// Shared lockers where an expired account still holds a role.
    var lockers: Int

    var id: String { member }
    /// The display name, or the start of the identifier.
    var label: String { name ?? "\(member.prefix(8))…" }
}

/// One field of the form of a policy.
struct PolicyField: Decodable, Equatable, Identifiable, Sendable {
    enum Input: String, Decodable, Sendable {
        case choice
        case set
        case text
    }

    struct Option: Decodable, Equatable, Identifiable, Sendable {
        var value: String
        var label: String

        var id: String { value }
    }

    /// Shown only when another field has this value.
    struct Condition: Decodable, Equatable, Sendable {
        var field: String
        var value: String
    }

    var id: String
    var label: String
    var help: String?
    var input: Input
    var options: [Option]
    var value: [String]
    var when: Condition?
}

/// The form of one account kind.
struct KindForm: Decodable, Equatable, Identifiable, Sendable {
    var kind: AccountKind
    var name: String
    var fields: [PolicyField]
    /// Rules without a field in this version, kept as they are.
    var kept: String?

    var id: String { kind.rawValue }
}

/// The values of the form being written: account kind, field, values.
struct PolicyDraft: Equatable, Sendable {
    private(set) var values: [AccountKind: [String: [String]]] = [:]

    init(_ form: [KindForm] = []) {
        for kind in form {
            values[kind.kind] = Dictionary(uniqueKeysWithValues: kind.fields.map { ($0.id, $0.value) })
        }
    }

    subscript(kind: AccountKind, field: String) -> [String] {
        get { values[kind]?[field] ?? [] }
        set { values[kind, default: [:]][field] = newValue }
    }

    func shows(_ field: PolicyField, of kind: AccountKind) -> Bool {
        guard let when = field.when else { return true }
        return self[kind, when.field].first == when.value
    }

    /// The argument of `org_propose`.
    var json: JSONValue {
        .array(
            AccountKind.offered.compactMap { kind -> JSONValue? in
                guard let fields = values[kind] else { return nil }
                let written = fields.mapValues { JSONValue.array($0.map(JSONValue.string)) }
                return .object(["kind": .string(kind.rawValue), "values": .object(written)])
            })
    }
}

/// A policy proposed from this iPhone.
struct PolicyProposal: Decodable, Equatable, Identifiable, Sendable {
    var request: String
    var counted: Int
    var required: Int
    var declined: Int
    var sent: Bool
    var rules: [KindLines]

    var id: String { request }
    var approved: Bool { counted >= required }
}

/// What to do with it.
enum ProposalStep: String, Sendable {
    case send
    case apply
    case cancel
}

/// A policy proposed by another owner.
struct PolicyReceived: Decodable, Equatable, Identifiable, Sendable {
    var request: String
    var locker: String
    var issuerName: String?
    var issuer: String
    var issuerFingerprint: String?
    var issuerVerified: Bool
    var canSign: Bool
    var rules: [KindLines]

    var id: String { request }
    var issuerLabel: String { issuerName ?? "\(issuer.prefix(8))…" }
}

struct OrgManagement: Decodable, Equatable, Sendable {
    var accounts: [OrgAccount]
    /// Owners of the policy locker: a policy takes the approval of two.
    var owners: Int
    var form: [KindForm]
    var proposals: [PolicyProposal]
    var received: [PolicyReceived]
}

/// Lockers an expired account left, and those that still hold it.
struct OrgRemoval: Decodable, Equatable, Sendable {
    var removed: Int
    var left: Int
}

/// The kind of an account being chosen, and its deadline.
struct KindDraft: Equatable, Sendable {
    var kind: AccountKind
    var limited: Bool
    var deadline: Date

    init(kind: AccountKind = .internal, notAfterMs: Int? = nil, now: Date = Date()) {
        self.kind = kind == .unknown ? .contractor : kind
        limited = notAfterMs != nil
        deadline = notAfterMs.map(Date.init(milliseconds:)) ?? now.addingTimeInterval(90 * 86_400)
    }

    /// An internal account has no deadline; any other lasts through its last day.
    var notAfterMs: Int? {
        guard kind != .internal, limited else { return nil }
        let day = Calendar.current.startOfDay(for: deadline)
        guard let next = Calendar.current.date(byAdding: .day, value: 1, to: day) else { return nil }
        return Int(next.timeIntervalSince1970 * 1000) - 1
    }
}

extension Date {
    init(milliseconds: Int) {
        self.init(timeIntervalSince1970: TimeInterval(milliseconds) / 1000)
    }

    /// « 31 mars 2027 ».
    var longDay: String { formatted(date: .long, time: .omitted) }
}

extension String {
    /// A fingerprint in groups of five characters.
    var grouped: String {
        var out = ""
        for (i, c) in enumerated() {
            if i > 0, i.isMultiple(of: 5) { out.append(" ") }
            out.append(c)
        }
        return out
    }
}

/// « 1 casier », « 2 casiers »: French counts 0 and 1 as singular.
func counted(_ n: Int, _ one: String, _ many: String) -> String {
    "\(n) \(n < 2 ? one : many)"
}
