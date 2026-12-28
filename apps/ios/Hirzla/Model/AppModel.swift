import Foundation
import Observation

/// What the application shows.
enum Phase: Equatable, Sendable {
    case starting
    case failed(String)
    case absent
    case locked
    case unlocked
}

/// Where an enrolment of this iPhone stands (ADR 0081, four steps as on Android).
enum EnrolStep: Equatable, Sendable {
    /// Step 2: the code to type on the computer; waiting for its answer.
    case code(String)
    /// Step 3: the member fingerprint to compare with the computer's.
    case compare(fingerprint: String)
    /// Step 4: the master password of the vault to create.
    case password(fingerprint: String)
}

/// The state of the interface and every action it offers. It holds no key: index data, and the
/// one value revealed on demand, for as long as a screen shows it.
@MainActor
@Observable
final class AppModel {
    private(set) var phase: Phase = .starting
    private(set) var status: VaultStatus?
    private(set) var entries: [SecretEntry] = []
    /// The registered vaults (ADR 0085).
    private(set) var vaults: [VaultInfo] = []
    /// The enrolment in progress, if any.
    private(set) var enrolment: EnrolStep?
    /// When the shared lockers were last synchronised.
    private(set) var syncedAt: Date?
    /// The kind of the account and the rules applied (ADR 0086); `nil` without a server.
    private(set) var organisation: OrgOverview?
    /// The accounts and the policy, for an owner of the policy locker; read on demand.
    private(set) var management: OrgManagement?
    /// What the last action on the organisation did, in French.
    var notice: String?
    /// The last refusal, in French, for a banner.
    var message: String?
    private(set) var busy = false
    var query = ""

    private let core: Core
    private let clipboard: any Clipboard
    private let browser: any Browser
    private let biometry: any Biometry
    private var backgroundSince: Date?
    private let now: @Sendable () -> Date

    init(
        core: Core = Core(), clipboard: any Clipboard = SystemClipboard(),
        browser: any Browser = SystemBrowser(),
        biometry: any Biometry = SystemBiometry(), now: @escaping @Sendable () -> Date = Date.init
    ) {
        self.core = core
        self.clipboard = clipboard
        self.browser = browser
        self.biometry = biometry
        self.now = now
    }

    /// « Face ID », « Touch ID »… when this device offers biometrics.
    var biometryName: String? { biometry.name() }

    /// Face ID / Touch ID can open the vault now.
    var canUnlockWithBiometrics: Bool {
        status?.biometrics == true && biometryName != nil
    }

    // MARK: Running a command

    /// Runs `action`, keeps its refusal for the banner, returns its result.
    @discardableResult
    private func run<T>(_ action: () async throws(CoreError) -> T) async -> T? {
        busy = true
        defer { busy = false }
        do {
            let value = try await action()
            message = nil
            return value
        } catch {
            message = error.message
            if error.code == "locked" { phase = .locked; entries = [] }
            return nil
        }
    }

    // MARK: Lifecycle

    func start(directory: URL) async {
        do {
            try await core.start(directory: directory)
            await refresh()
        } catch {
            phase = .failed(error.message)
        }
    }

    /// Reads the state of the vault and the list when open.
    func refresh() async {
        guard let status = await run({ () async throws(CoreError) in try await core.status() }) else {
            if phase == .starting { phase = .failed(message ?? "Le noyau ne répond pas.") }
            return
        }
        self.status = status
        if let list = try? await core.listVaults() { vaults = list }
        if status.state != .unlocked || !status.joined { forgetOrganisation() }
        switch status.state {
        case .absent: phase = .absent
        case .locked: phase = .locked; entries = []
        case .unlocked:
            phase = .unlocked
            await search()
        }
    }

    // MARK: Vaults (ADR 0085)

    /// Makes `vault` the active one; its core starts when needed.
    func select(_ vault: VaultInfo) async {
        guard !vault.active else { return }
        query = ""
        entries = []
        forgetOrganisation()
        if await run({ () async throws(CoreError) in try await core.selectVault(vault.id) }) != nil {
            await refresh()
        }
    }

    /// One more vault, named `alias`, locked once created; it becomes the active one.
    @discardableResult
    func createAnother(alias: String, password: String, confirmation: String) async -> Bool {
        let alias = alias.trimmingCharacters(in: .whitespaces)
        guard !alias.isEmpty else {
            message = "Donnez un nom au coffre."
            return false
        }
        let done = await run { () async throws(CoreError) in
            try await core.create(password: password, confirmation: confirmation, alias: alias)
        } != nil
        if done { await refresh() }
        return done
    }

    /// Erases the active vault from this iPhone (ADR 0091, `docs/api-locale.md` § 26), once
    /// the screen held the first confirmation back 5 seconds. The second confirmation is
    /// `password`, or Face ID / Touch ID when `nil`: the vault is locked, then opened again.
    /// The other vault, if any, becomes the active one.
    @discardableResult
    func eraseVault(password: String?) async -> Bool {
        let done = await run { () async throws(CoreError) in
            try await core.eraseVault(password: password)
        } != nil
        guard done else {
            // Nothing was erased, but the vault was locked by the second confirmation. The
            // sheet stays to try again; the state is read once it closes (`erasureClosed`).
            if let refusal = message { message = "\(refusal) Rien n'a été supprimé." }
            return false
        }
        entries = []
        query = ""
        syncedAt = nil
        forgetOrganisation()
        await refresh()
        return true
    }

    /// The erasure sheet closed without erasing: the vault it locked is shown as such.
    func erasureClosed() async {
        let refusal = message
        await refresh()
        message = refusal
    }

    // MARK: Server (ADR 0081)

    /// Step 1: the invitation link. With registered vaults, the vault to come is one more.
    func enrolStart(link: String, alias: String?) async {
        let link = link.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !link.isEmpty else {
            message = "Collez le lien d'invitation."
            return
        }
        if let code = await run({ () async throws(CoreError) in
            try await core.enrolStart(link: link, alias: alias)
        }) {
            enrolment = .code(code)
        }
    }

    /// Step 2: asks once whether the computer answered. The view calls it every few seconds.
    func enrolPoll() async {
        guard case .code = enrolment else { return }
        if let answer = await run({ () async throws(CoreError) in try await core.enrolWait() }),
            let fingerprint = answer
        {
            enrolment = .compare(fingerprint: fingerprint)
        }
    }

    /// Step 3: the fingerprints are identical.
    func enrolConfirm() {
        if case .compare(let fingerprint) = enrolment { enrolment = .password(fingerprint: fingerprint) }
    }

    /// Step 4: creates the vault, joins, synchronises.
    @discardableResult
    func enrolFinish(password: String, confirmation: String) async -> Bool {
        guard case .password(let fingerprint) = enrolment else { return false }
        let done = await run { () async throws(CoreError) in
            try await core.enrolFinish(password: password, confirmation: confirmation, fingerprint: fingerprint)
        } != nil
        if done {
            enrolment = nil
            syncedAt = now()
            await refresh()
        }
        return done
    }

    /// Abandons the enrolment; nothing stays.
    func enrolCancel() async {
        enrolment = nil
        await run { () async throws(CoreError) in try await core.enrolCancel() }
        await refresh()
    }

    /// Synchronises the shared lockers of the open vault, when it is joined to a server.
    func sync() async {
        guard phase == .unlocked, status?.joined == true else { return }
        if await run({ () async throws(CoreError) in try await core.serverSync() }) != nil {
            syncedAt = now()
            await search()
        }
    }

    func deviceCode() async -> String? {
        await run { () async throws(CoreError) in try await core.deviceCode() } ?? nil
    }

    // MARK: Organisation (ADR 0086)

    private func forgetOrganisation() {
        organisation = nil
        management = nil
        notice = nil
    }

    /// Reads the organisation again, and its management when it was open.
    func loadOrganisation() async {
        guard phase == .unlocked, status?.joined == true else { return }
        guard let answer = await run({ () async throws(CoreError) in try await core.orgOverview() }) else { return }
        organisation = answer
        if answer?.owner != true {
            management = nil
        } else if management != nil {
            await openManagement()
        }
    }

    /// Reads the accounts and the policy: every shared locker is read, so only on demand.
    func openManagement() async {
        if let answer = await run({ () async throws(CoreError) in try await core.orgManagement() }) {
            management = answer
        }
    }

    /// An action succeeded: says so, over what is true now.
    private func organised(_ said: String) async {
        await loadOrganisation()
        notice = said
    }

    @discardableResult
    func createPolicyLocker() async -> Bool {
        notice = nil
        let done = await run { () async throws(CoreError) in try await core.orgCreate() } != nil
        if done {
            await organised("Casier de politique créé. Donnez son identifiant et son empreinte à l'administrateur du serveur.")
        }
        return done
    }

    /// Confirms the fingerprint of the policy locker, as typed from what the administrator gave.
    @discardableResult
    func confirmPolicyLocker(fingerprint: String) async -> Bool {
        notice = nil
        let done = await run { () async throws(CoreError) in
            try await core.orgConfirm(fingerprint: fingerprint)
        } != nil
        if done { await organised("Empreinte du casier de politique confirmée.") }
        return done
    }

    /// Accounts of the directory whose kind is not published yet.
    func findAccounts(_ text: String) async -> [OrgAccount]? {
        notice = nil
        guard let found = await run({ () async throws(CoreError) in try await core.orgFind(text) }) else { return nil }
        let published = Set((management?.accounts ?? []).filter(\.published).map(\.member))
        let rest = found.filter { !published.contains($0.member) }
        if rest.isEmpty { notice = "Aucun autre compte trouvé." }
        return rest
    }

    /// Publishes the kind of accounts, in one gesture; stops at the first refusal.
    @discardableResult
    func publishKinds(_ choices: [(account: OrgAccount, draft: KindDraft)]) async -> Bool {
        notice = nil
        for choice in choices {
            let done = await run { () async throws(CoreError) in
                try await core.orgSetKind(member: choice.account.member, choice.draft)
            } != nil
            guard done else { return false }
        }
        if choices.count == 1, let only = choices.first {
            await organised("Type publié pour \(only.account.label).")
        } else {
            await organised("Types publiés pour \(counted(choices.count, "compte", "comptes")).")
        }
        return true
    }

    @discardableResult
    func removeExpired(_ account: OrgAccount) async -> Bool {
        notice = nil
        guard let removal = await run({ () async throws(CoreError) in
            try await core.orgRemoveExpired(member: account.member)
        }) else { return false }
        var said = "\(account.label) retiré de \(counted(removal.removed, "casier", "casiers"))."
        if removal.left > 0 {
            said += " \(counted(removal.left, "casier garde", "casiers gardent")) ce compte : demandez à un propriétaire de le retirer."
        }
        await organised(said)
        return true
    }

    @discardableResult
    func propose(_ draft: PolicyDraft) async -> Bool {
        notice = nil
        guard let proposal = await run({ () async throws(CoreError) in try await core.orgPropose(draft) }) else {
            return false
        }
        await organised(
            proposal.sent
                ? "Politique proposée aux autres propriétaires."
                : "Politique préparée, mais pas encore envoyée : renvoyez-la quand le serveur répondra.")
        return true
    }

    /// Approves or declines a policy proposed by another owner.
    func respond(to received: PolicyReceived, accept: Bool) async {
        notice = nil
        let done = await run { () async throws(CoreError) in
            try await core.orgRespond(received, accept: accept)
        } != nil
        guard done else { return }
        await organised(
            accept
                ? "Accord signé et envoyé à \(received.issuerLabel)."
                : "Politique refusée. \(received.issuerLabel) en sera prévenu.")
    }

    /// Sends, publishes or abandons a policy proposed from this iPhone.
    func proceed(_ proposal: PolicyProposal, _ step: ProposalStep) async {
        notice = nil
        let done = await run { () async throws(CoreError) in try await core.orgProceed(proposal, step) } != nil
        guard done else { return }
        switch step {
        case .send: await organised("Demande envoyée aux autres propriétaires.")
        case .apply: await organised("Politique publiée. Chaque appareil l'applique à sa prochaine synchronisation.")
        case .cancel: await organised("Proposition abandonnée.")
        }
    }

    /// The application left the screen: the time is noted. The system may suspend the core
    /// with it; the lock is checked on return.
    func didEnterBackground() {
        backgroundSince = now()
    }

    /// The application is back: the vault is locked if it stayed away longer than the vault's
    /// automatic lock delay (ADR 0033), and the state read again.
    ///
    /// Only after the background: the application is also briefly inactive under a system sheet
    /// (Face ID), which needs no refresh.
    func didBecomeActive() async {
        guard backgroundSince != nil else { return }
        defer { backgroundSince = nil }
        if let since = backgroundSince, phase == .unlocked,
            now().timeIntervalSince(since) >= TimeInterval(status?.autoLockS ?? 0)
        {
            await lock()
            return
        }
        if phase != .starting {
            await refresh()
            await sync()
        }
    }

    // MARK: Vault

    @discardableResult
    func create(password: String, confirmation: String) async -> Bool {
        let done = await run { () async throws(CoreError) in
            try await core.create(password: password, confirmation: confirmation)
        } != nil
        if done { await refresh() }
        return done
    }

    func unlock(password: String) async {
        if await run({ () async throws(CoreError) in try await core.unlock(password: password) }) != nil {
            await refresh()
        }
    }

    func unlockWithBiometrics() async {
        if await run({ () async throws(CoreError) in try await core.unlockWithBiometrics() }) != nil {
            await refresh()
        }
    }

    /// Adds Face ID / Touch ID; the master password is retyped (ADR 0075 § 1).
    @discardableResult
    func enrolBiometrics(password: String) async -> Bool {
        let done = await run { () async throws(CoreError) in
            try await core.enrolBiometrics(password: password)
        } != nil
        await refresh()
        return done
    }

    func removeBiometrics() async {
        await run { () async throws(CoreError) in try await core.removeBiometrics() }
        await refresh()
    }

    /// Locks every vault whose core runs.
    func lock() async {
        await run { () async throws(CoreError) in try await core.lockAll() }
        entries = []
        await refresh()
    }

    // MARK: Secrets

    func search() async {
        let query = self.query
        if let list = await run({ () async throws(CoreError) in try await core.list(query: query) }) {
            entries = list
        }
    }

    func reveal(_ entry: SecretEntry, _ field: SecretField) async -> String? {
        await run { () async throws(CoreError) in try await core.reveal(entry, field: field) }
    }

    /// Copies a field; the system erases it after the vault's delay.
    func copy(_ entry: SecretEntry, _ field: SecretField) async -> Bool {
        guard let value = await reveal(entry, field) else { return false }
        clipboard.copy(value, clearAfter: status?.clipboardClearS ?? 30)
        return true
    }

    func copyText(_ value: String) {
        clipboard.copy(value, clearAfter: status?.clipboardClearS ?? 30)
    }

    /// Opens a site of the record in the browser: the interface names the site, the core reads
    /// its address in the vault, `http` or `https` only (HIR-66).
    func openSite(_ entry: SecretEntry, host: String) async {
        guard
            let address = await run({ () async throws(CoreError) in
                try await core.webAddress(entry, host: host)
            })
        else { return }
        guard let url = URL(string: address), ["https", "http"].contains(url.scheme ?? ""),
            await browser.open(url)
        else {
            message = "Le navigateur n'a pas pu être ouvert."
            return
        }
    }

    /// Creates `draft`, or changes `editing` into it.
    @discardableResult
    func save(_ draft: LoginDraft, editing: SecretEntry? = nil) async -> Bool {
        let trimmed = draft.title.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            message = "Le titre est obligatoire."
            return false
        }
        let done: Bool
        if let editing {
            done = await run { () async throws(CoreError) in try await core.updateLogin(editing, draft) } != nil
        } else {
            done = await run { () async throws(CoreError) in try await core.createLogin(draft) } != nil
        }
        if done { await search() }
        return done
    }

    func delete(_ entry: SecretEntry) async {
        if await run({ () async throws(CoreError) in try await core.delete(entry) }) != nil {
            entries.removeAll { $0.id == entry.id && $0.locker == entry.locker }
        }
    }

    func generate(length: Int = 24, symbols: Bool = true) async -> String? {
        await run { () async throws(CoreError) in try await core.generate(length: length, symbols: symbols) }
    }

    /// The current code, or `nil` when the secret has none (no banner then).
    func totp(_ entry: SecretEntry) async -> TotpCode? {
        do {
            return try await core.totp(entry)
        } catch {
            if error.code != "not_found" { message = error.message }
            return nil
        }
    }

    @discardableResult
    func setTotp(_ entry: SecretEntry, input: String) async -> Bool {
        await run { () async throws(CoreError) in try await core.setTotp(entry, input: input) } != nil
    }
}
