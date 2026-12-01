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

/// The state of the interface and every action it offers. It holds no key: index data, and the
/// one value revealed on demand, for as long as a screen shows it.
@MainActor
@Observable
final class AppModel {
    private(set) var phase: Phase = .starting
    private(set) var status: VaultStatus?
    private(set) var entries: [SecretEntry] = []
    /// The last refusal, in French, for a banner.
    var message: String?
    private(set) var busy = false
    var query = ""

    private let core: Core
    private let clipboard: any Clipboard
    private let biometry: any Biometry
    private var backgroundSince: Date?
    private let now: @Sendable () -> Date

    init(
        core: Core = Core(), clipboard: any Clipboard = SystemClipboard(),
        biometry: any Biometry = SystemBiometry(), now: @escaping @Sendable () -> Date = Date.init
    ) {
        self.core = core
        self.clipboard = clipboard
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
        switch status.state {
        case .absent: phase = .absent
        case .locked: phase = .locked; entries = []
        case .unlocked:
            phase = .unlocked
            await search()
        }
    }

    /// The application left the screen: the time is noted. The system may suspend the core
    /// with it; the lock is checked on return.
    func didEnterBackground() {
        backgroundSince = now()
    }

    /// The application is back: the vault is locked if it stayed away longer than the vault's
    /// automatic lock delay (ADR 0033), and the state read again.
    func didBecomeActive() async {
        defer { backgroundSince = nil }
        if let since = backgroundSince, phase == .unlocked,
            now().timeIntervalSince(since) >= TimeInterval(status?.autoLockS ?? 0)
        {
            await lock()
            return
        }
        if phase != .starting { await refresh() }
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

    func lock() async {
        await run { () async throws(CoreError) in try await core.lock() }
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
