import Foundation

/// A JSON value of a command.
enum JSONValue: Encodable, Sendable {
    case string(String)
    case int(Int)
    case bool(Bool)
    case array([JSONValue])
    case object([String: JSONValue])
    case null

    func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self {
        case .string(let s): try c.encode(s)
        case .int(let i): try c.encode(i)
        case .bool(let b): try c.encode(b)
        case .array(let a): try c.encode(a)
        case .object(let o): try c.encode(o)
        case .null: try c.encodeNil()
        }
    }
}

/// A reply that may be `null`: its value then.
protocol OptionalReply {
    static var absent: Self { get }
}

extension Optional: OptionalReply {
    static var absent: Optional { nil }
}

/// The typed client of the core (`apps/ios/core/src/bridge.rs`). Every call runs off the main
/// thread: unlocking derives Argon2id, and Face ID waits for the user.
final class Core: Sendable {
    private let transport: any CoreTransport

    init(transport: any CoreTransport = FFITransport()) {
        self.transport = transport
    }

    private struct Envelope<T: Decodable>: Decodable {
        var ok: T?
        var error: CoreError?
    }

    /// Sends `command` and decodes the `ok` of the reply as `T`.
    func send<T: Decodable & Sendable>(
        _ command: String, _ fields: [String: JSONValue] = [:], as type: T.Type = T.self
    ) async throws(CoreError) -> T {
        var body = fields
        body["cmd"] = .string(command)
        let encoder = JSONEncoder()
        encoder.outputFormatting = .sortedKeys
        guard var request = try? encoder.encode(body) else { throw CoreError.undecodable }
        let transport = self.transport
        let sent = request
        var reply = await Task.detached(priority: .userInitiated) {
            var copy = sent
            return transport.roundTrip(&copy)
        }.value
        request.wipe()
        defer { reply.wipe() }
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        guard let envelope = try? decoder.decode(Envelope<T>.self, from: reply) else {
            throw CoreError.undecodable
        }
        if let error = envelope.error { throw error }
        if let value = envelope.ok { return value }
        if let nothing = Nothing() as? T { return nothing }
        // `ok: null` is the answer of an optional reply. Not through `ExpressibleByNilLiteral`:
        // the optimiser of Swift 6.3 crashes on that cast once `send` is specialised (release).
        if let optional = T.self as? any OptionalReply.Type, let none = optional.absent as? T {
            return none
        }
        throw CoreError.undecodable
    }

    private func done(_ command: String, _ fields: [String: JSONValue] = [:]) async throws(CoreError) {
        _ = try await send(command, fields, as: Nothing.self)
    }

    private static func target(_ entry: SecretEntry) -> [String: JSONValue] {
        ["locker": .string(entry.locker), "id": .string(entry.id)]
    }

    private static func optional(_ s: String) -> JSONValue {
        s.isEmpty ? .null : .string(s)
    }

    private static func login(_ d: LoginDraft) -> [String: JSONValue] {
        [
            "title": .string(d.title), "username": optional(d.username),
            "password": optional(d.password), "url": optional(d.url), "notes": optional(d.notes),
        ]
    }

    // MARK: Commands

    /// Starts the core on its thread, in the application's private directory.
    func start(directory: URL) async throws(CoreError) {
        try await done("start", ["dir": .string(directory.path)])
    }

    func status() async throws(CoreError) -> VaultStatus {
        try await send("status")
    }

    /// Creates a vault: the first one stays open, one more (named `alias`) is locked.
    func create(password: String, confirmation: String, alias: String? = nil) async throws(CoreError) {
        try await done(
            "create",
            [
                "password": .string(password), "confirmation": .string(confirmation),
                "alias": alias.map(JSONValue.string) ?? .null,
            ])
    }

    // MARK: Vaults (ADR 0085)

    func listVaults() async throws(CoreError) -> [VaultInfo] {
        try await send("list_vaults")
    }

    func selectVault(_ id: String) async throws(CoreError) {
        try await done("select_vault", ["vault": .string(id)])
    }

    func lockAll() async throws(CoreError) {
        try await done("lock_all")
    }

    /// Erases the active vault (ADR 0091): the core locks it, has it opened again by
    /// `password`, or by Face ID / Touch ID when `nil`, then erases it.
    func eraseVault(password: String?) async throws(CoreError) {
        try await done("erase_vault", ["password": password.map(JSONValue.string) ?? .null])
    }

    // MARK: Server (ADR 0081)

    /// Starts the enrolment with an invitation link: the code to type on the computer.
    func enrolStart(link: String, alias: String?) async throws(CoreError) -> String {
        try await send("enrol_start", ["link": .string(link), "alias": alias.map(JSONValue.string) ?? .null])
    }

    /// The member fingerprint once the computer answered, `nil` while waiting.
    func enrolWait() async throws(CoreError) -> String? {
        try await send("enrol_wait", as: Optional<String>.self)
    }

    func enrolFinish(password: String, confirmation: String, fingerprint: String) async throws(CoreError) {
        try await done(
            "enrol_finish",
            [
                "password": .string(password), "confirmation": .string(confirmation),
                "fingerprint": .string(fingerprint),
            ])
    }

    func enrolCancel() async throws(CoreError) {
        try await done("enrol_cancel")
    }

    /// Synchronises the shared lockers: how many.
    func serverSync() async throws(CoreError) -> Int {
        try await send("server_sync")
    }

    /// The code this iPhone showed while joining, `nil` when no server is joined.
    func deviceCode() async throws(CoreError) -> String? {
        try await send("device_code", as: Optional<String>.self)
    }

    // MARK: Organisation (ADR 0086)

    /// `nil` in Self mode.
    func orgOverview() async throws(CoreError) -> OrgOverview? {
        try await send("org_overview", as: Optional<OrgOverview>.self)
    }

    func orgCreate() async throws(CoreError) -> PolicyLocker {
        try await send("org_create")
    }

    func orgConfirm(fingerprint: String) async throws(CoreError) {
        try await done("org_confirm", ["fingerprint": .string(fingerprint)])
    }

    func orgManagement() async throws(CoreError) -> OrgManagement {
        try await send("org_management")
    }

    func orgFind(_ text: String) async throws(CoreError) -> [OrgAccount] {
        try await send("org_find", ["text": .string(text)])
    }

    func orgSetKind(member: String, _ draft: KindDraft) async throws(CoreError) {
        try await done(
            "org_set_kind",
            [
                "member": .string(member), "kind": .string(draft.kind.rawValue),
                "not_after_ms": draft.notAfterMs.map(JSONValue.int) ?? .null,
            ])
    }

    func orgRemoveExpired(member: String) async throws(CoreError) -> OrgRemoval {
        try await send("org_remove_expired", ["member": .string(member)])
    }

    func orgPropose(_ draft: PolicyDraft) async throws(CoreError) -> PolicyProposal {
        try await send("org_propose", ["kinds": draft.json])
    }

    func orgRespond(_ received: PolicyReceived, accept: Bool) async throws(CoreError) {
        try await done(
            "org_respond",
            [
                "locker": .string(received.locker), "request": .string(received.request),
                "accept": .bool(accept),
            ])
    }

    func orgProceed(_ proposal: PolicyProposal, _ step: ProposalStep) async throws(CoreError) {
        try await done("org_proceed", ["request": .string(proposal.request), "step": .string(step.rawValue)])
    }

    func unlock(password: String) async throws(CoreError) {
        try await done("unlock", ["password": .string(password)])
    }

    func unlockWithBiometrics() async throws(CoreError) {
        try await done("unlock_biometrics")
    }

    func enrolBiometrics(password: String) async throws(CoreError) {
        _ = try await send("enrol_biometrics", ["password": .string(password)], as: Int.self)
    }

    func removeBiometrics() async throws(CoreError) {
        try await done("remove_biometrics")
    }

    func lock() async throws(CoreError) {
        try await done("lock")
    }

    func list(query: String) async throws(CoreError) -> [SecretEntry] {
        try await send("list", ["query": Self.optional(query)])
    }

    func reveal(_ entry: SecretEntry, field: SecretField) async throws(CoreError) -> String {
        var fields = Self.target(entry)
        fields["field"] = .string(field.rawValue)
        return try await send("reveal", fields)
    }

    func createLogin(_ draft: LoginDraft) async throws(CoreError) -> CreatedSecret {
        try await send("create_login", Self.login(draft))
    }

    func updateLogin(_ entry: SecretEntry, _ draft: LoginDraft) async throws(CoreError) {
        try await done("update_login", Self.login(draft).merging(Self.target(entry)) { a, _ in a })
    }

    /// The address the vault holds for `host`, a site of the record: `http` or `https` only.
    func webAddress(_ entry: SecretEntry, host: String) async throws(CoreError) -> String {
        var fields = Self.target(entry)
        fields["host"] = .string(host)
        return try await send("web_address", fields)
    }

    func delete(_ entry: SecretEntry) async throws(CoreError) {
        try await done("delete", Self.target(entry))
    }

    func generate(length: Int, symbols: Bool) async throws(CoreError) -> String {
        try await send("generate", ["length": .int(length), "symbols": .bool(symbols)])
    }

    func totp(_ entry: SecretEntry) async throws(CoreError) -> TotpCode {
        try await send("totp", Self.target(entry))
    }

    func setTotp(_ entry: SecretEntry, input: String) async throws(CoreError) {
        var fields = Self.target(entry)
        fields["input"] = .string(input)
        try await done("set_totp", fields)
    }
}
