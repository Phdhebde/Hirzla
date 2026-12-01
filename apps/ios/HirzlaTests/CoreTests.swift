import Foundation
import Testing

@testable import Hirzla

/// The typed client: what it sends, what it understands, what it refuses.
@Suite struct CoreTests {
    let transport = FakeTransport()
    var core: Core { Core(transport: transport) }

    @Test func commandsAreSentWithTheirFieldsAndNulls() async throws {
        transport.reply("create_login", #"{"ok":{"locker":"aa","id":"bb"}}"#)
        let created = try await core.createLogin(
            LoginDraft(title: "Banque", username: "alice", password: "s3cr3t", url: "", notes: ""))
        #expect(created == CreatedSecret(locker: "aa", id: "bb"))
        let sent = transport.request(0)
        #expect(sent["cmd"] as? String == "create_login")
        #expect(sent["title"] as? String == "Banque")
        #expect(sent["password"] as? String == "s3cr3t")
        // Empty fields are sent as null, never as "".
        #expect(sent["url"] is NSNull)
        #expect(sent["notes"] is NSNull)
    }

    @Test func wipeZeroesEveryByteAndKeepsTheLength() {
        var data = Data("mot-de-passe-maître".utf8)
        let count = data.count
        data.wipe()
        #expect(data.count == count)
        #expect(data.allSatisfy { $0 == 0 })
        var empty = Data()
        empty.wipe()
        #expect(empty.isEmpty)
    }

    @Test func statusIsDecodedFromSnakeCase() async throws {
        transport.reply("status", Replies.status("locked", biometrics: true, canEnrol: true, autoLock: 120))
        let status = try await core.status()
        #expect(
            status
                == VaultStatus(
                    state: .locked, biometrics: true, canEnrolBiometrics: true, clipboardClearS: 30,
                    autoLockS: 120, joined: false, alias: "principal", vaults: 1))
    }

    @Test func optionalRepliesDecodeNullAsNil() async throws {
        transport.reply("enrol_wait", #"{"ok":null}"#)
        #expect(try await core.enrolWait() == nil)
        transport.replace("enrol_wait", #"{"ok":"SHA-256 ab:cd"}"#)
        #expect(try await core.enrolWait() == "SHA-256 ab:cd")
        transport.reply("device_code", #"{"ok":null}"#)
        #expect(try await core.deviceCode() == nil)
    }

    @Test func aVaultIsCreatedWithItsAliasOrNone() async throws {
        transport.reply("create", Replies.done)
        try await core.create(password: "p", confirmation: "p")
        try await core.create(password: "p", confirmation: "p", alias: "Travail")
        #expect(transport.request(0)["alias"] is NSNull)
        #expect(transport.request(1)["alias"] as? String == "Travail")
    }

    @Test func refusalsCarryTheirCodeAndFrenchMessage() async {
        transport.reply("unlock", #"{"error":{"code":"throttled","message":"Trop d'essais. Réessayez dans 4 s.","retry_after_s":4}}"#)
        await #expect(throws: CoreError(code: "throttled", message: "Trop d'essais. Réessayez dans 4 s.", retryAfterS: 4)) {
            try await core.unlock(password: "x")
        }
    }

    @Test func anUnreadableReplyIsAProtocolError() async {
        transport.reply("status", "pas du JSON")
        await #expect(throws: CoreError.undecodable) { try await core.status() }
        transport.reply("lock", #"{"ok":42}"#)
        transport.reply("reveal", #"{"ok":null}"#)
        let entry = SecretEntry(locker: "aa", id: "01", title: "t", username: nil, hosts: [], favorite: false)
        await #expect(throws: CoreError.undecodable) { try await core.reveal(entry, field: .password) }
    }

    @Test func updateCarriesTheTargetAndTheLogin() async throws {
        transport.reply("update_login", Replies.done)
        let entry = SecretEntry(locker: "aa", id: "01", title: "t", username: nil, hosts: [], favorite: false)
        try await core.updateLogin(entry, LoginDraft(title: "Nouveau"))
        let sent = transport.request(0)
        #expect(sent["locker"] as? String == "aa")
        #expect(sent["id"] as? String == "01")
        #expect(sent["title"] as? String == "Nouveau")
    }
}
