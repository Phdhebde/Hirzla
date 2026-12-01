import Foundation
import Testing

@testable import Hirzla

/// The real core, on its thread in this process, through the C bridge (ADR 0090 § 2 and 3):
/// the in-process transport, the vault file in the simulator's container, Argon2id, the
/// keychain factor. One core per process, so one serialized suite and one vault.
@Suite(.serialized) struct EmbeddedCoreTests {
    static let master = "Mot-de-passe-du-simulateur-5e19"
    static let core = Core()
    static let directory: URL = {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("hirzla-tests-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }()

    /// Starts the core once and creates the vault once.
    static func ready() async throws -> Core {
        try await core.start(directory: directory)
        if try await core.status().state == .absent {
            try await core.create(password: master, confirmation: master)
        }
        if try await core.status().state == .locked {
            try await core.unlock(password: master)
        }
        return core
    }

    @Test func aSecondStartIsHarmless() async throws {
        let core = try await Self.ready()
        try await core.start(directory: Self.directory)
        #expect(try await core.status().state == .unlocked)
    }

    @Test func theVaultIsWrittenInThePrivateDirectory() async throws {
        _ = try await Self.ready()
        let vault = Self.directory.appendingPathComponent("coffre.hirzla")
        #expect(FileManager.default.fileExists(atPath: vault.path))
        // The endpoint is in this process: no socket file.
        let core = Self.directory.appendingPathComponent("core")
        let files = (try? FileManager.default.contentsOfDirectory(atPath: core.path)) ?? []
        #expect(!files.contains { $0.hasSuffix(".sock") })
    }

    @Test func aLoginRoundTripsThroughTheCore() async throws {
        let core = try await Self.ready()
        let created = try await core.createLogin(
            LoginDraft(
                title: "Routeur", username: "admin", password: "p@ss-routeur-9", url: "https://192.0.2.1",
                notes: "Salle serveur"))
        let found = try await core.list(query: "routeur")
        let entry = try #require(found.first { $0.id == created.id })
        #expect(entry.username == "admin")
        #expect(try await core.reveal(entry, field: .password) == "p@ss-routeur-9")
        #expect(try await core.reveal(entry, field: .notes) == "Salle serveur")

        try await core.setTotp(entry, input: "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
        let code = try await core.totp(entry)
        #expect(code.code.count == 6)
        #expect((1...30).contains(code.secondsLeft))

        try await core.delete(entry)
        #expect(try await core.list(query: "routeur").allSatisfy { $0.id != created.id })
    }

    @Test func lockAndUnlock() async throws {
        let core = try await Self.ready()
        try await core.lock()
        #expect(try await core.status().state == .locked)
        await #expect(throws: CoreError.self) { try await core.list(query: "") }
        do {
            try await core.unlock(password: "pas le bon mot de passe")
            Issue.record("a wrong password opened the vault")
        } catch {
            #expect(error.code == "unlock_failed")
        }
        try await core.unlock(password: Self.master)
        #expect(try await core.status().state == .unlocked)
    }

    @Test func theKeychainMethodIsCompiledIn() async throws {
        let core = try await Self.ready()
        // kind 9 is offered on iOS; whether biometrics are enrolled is the system's business.
        #expect(try await core.status().canEnrolBiometrics)
    }

    /// Without enrolled biometrics (the default simulator), the enrolment's read-back fails:
    /// nothing is enrolled and the password still opens the vault.
    @Test(.enabled(if: SystemBiometry().name() == nil))
    func withoutBiometricsNothingIsEnrolled() async throws {
        let core = try await Self.ready()
        do {
            try await core.enrolBiometrics(password: Self.master)
            Issue.record("enrolled without biometrics")
        } catch {
            #expect(error.code == "method")
        }
        #expect(try await core.status().biometrics == false)
    }

    @Test func malformedCommandsAreRefused() async throws {
        let core = try await Self.ready()
        do {
            let _: Nothing = try await core.send("shutdown")
            Issue.record("shutdown accepted")
        } catch {
            #expect(error.code == "invalid")
        }
        #expect(try await core.status().state == .unlocked)
    }

    /// ADR 0085 on iOS: one more vault has its own core thread and its own password.
    @Test func oneMoreVaultRunsOnItsOwnThread() async throws {
        let core = try await Self.ready()
        let before = try await core.listVaults()
        if !before.contains(where: { $0.alias == "Seconde" }) {
            try await core.create(password: "Mot-de-passe-second-coffre", confirmation: "Mot-de-passe-second-coffre", alias: "Seconde")
        }
        let vaults = try await core.listVaults()
        let second = try #require(vaults.first { $0.alias == "Seconde" })
        let first = try #require(vaults.first { $0.alias == "principal" })
        try await core.selectVault(second.id)
        #expect(try await core.status().alias == "Seconde")
        if try await core.status().state == .locked {
            try await core.unlock(password: "Mot-de-passe-second-coffre")
        }
        #expect(try await core.list(query: "routeur").isEmpty)
        try await core.lockAll()
        #expect(try await core.listVaults().allSatisfy { !$0.isOpen })
        // Back to the first one, which the other tests expect open.
        try await core.selectVault(first.id)
        try await core.unlock(password: Self.master)
        #expect(try await core.status().alias == "principal")
        // The second vault's file, in its own slot.
        #expect(FileManager.default.fileExists(atPath: Self.directory.appendingPathComponent("coffre-1.hirzla").path))
    }
}
