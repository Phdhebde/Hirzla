import Foundation
import Testing

@testable import Hirzla

/// The « Organisation » screen (ADR 0086), fed with what the Rust tests of `hirzla-screens`
/// write in `organisation.json`: the reply of the core is decoded as it is.
@MainActor
@Suite struct OrganisationTests {
    let transport = FakeTransport()

    /// The part `name` of the fixture, as the reply of a command.
    private func fixture(_ name: String) throws -> String {
        let url = try #require(Bundle(for: FakeTransport.self).url(forResource: "organisation", withExtension: "json"))
        let all = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        let part = try #require(all[name])
        let reply = try JSONSerialization.data(withJSONObject: ["ok": part])
        return String(decoding: reply, as: UTF8.self)
    }

    private func model() -> AppModel {
        AppModel(core: Core(transport: transport), clipboard: FakeClipboard(), biometry: FakeBiometry(enrolled: nil))
    }

    private func joined() async throws -> AppModel {
        transport.reply("status", Replies.status("unlocked", joined: true))
        transport.reply("list_vaults", Replies.vaults)
        transport.reply("list", Replies.entries)
        transport.reply("org_overview", try fixture("overview"))
        transport.reply("org_management", try fixture("management"))
        let m = model()
        await m.refresh()
        await m.loadOrganisation()
        return m
    }

    @Test func theOverviewSaysWhatApplies() async throws {
        let m = try await joined()
        let o = try #require(m.organisation)
        #expect(o.kind == .contractor)
        #expect(o.owner)
        #expect(o.locker?.verified == false)
        #expect(o.rules.first?.local == "15 min")
        #expect(o.limits.forced == [RuleLine.autoLock])
        #expect(o.limits.allowBiometrics)
        // The management reads every shared locker: only when asked for.
        #expect(!transport.commands.contains("org_management"))
    }

    @Test func withoutAServerNothingIsAsked() async {
        transport.reply("status", Replies.status("unlocked"))
        transport.reply("list", Replies.entries)
        let m = model()
        await m.refresh()
        await m.loadOrganisation()
        #expect(m.organisation == nil)
        #expect(!transport.commands.contains("org_overview"))
    }

    @Test func biometricsMayBeForbidden() {
        #expect(!OrgLimits(methods: [1, 6, 7], forced: []).allowBiometrics)
        #expect(OrgLimits(methods: [1, 6, 9], forced: []).allowBiometrics)
    }

    @Test func aWrongFingerprintIsRefusedAndNothingChanges() async throws {
        let m = try await joined()
        transport.reply("org_confirm", Replies.error("org_fingerprint_mismatch", "Empreinte différente."))
        let refused = await m.confirmPolicyLocker(fingerprint: "ABCDE")
        #expect(!refused)
        #expect(m.message == "Empreinte différente.")
        #expect(m.notice == nil)
        transport.replace("org_confirm", Replies.done)
        let confirmed = await m.confirmPolicyLocker(fingerprint: "ABCDEFGHIJKLMNOPQRST")
        #expect(confirmed)
        #expect(m.notice == "Empreinte du casier de politique confirmée.")
    }

    @Test func kindsArePublishedWithTheirDeadline() async throws {
        let m = try await joined()
        await m.openManagement()
        transport.reply("org_set_kind", Replies.done)
        let management = try #require(m.management)
        let rest = management.accounts.filter { !$0.published }
        #expect(rest.count == 2)
        var limited = KindDraft(kind: .contractor)
        limited.limited = true
        let done = await m.publishKinds([(rest[0], KindDraft()), (rest[1], limited)])
        #expect(done)
        #expect(m.notice == "Types publiés pour 2 comptes.")
        let first = try #require(transport.commands.firstIndex(of: "org_set_kind"))
        #expect(transport.request(first)["kind"] as? String == "internal")
        #expect(transport.request(first)["not_after_ms"] is NSNull)
        #expect(transport.request(first + 1)["not_after_ms"] as? Int == limited.notAfterMs)
        // The accounts are read again, after the overview.
        #expect(transport.commands.last == "org_management")
    }

    @Test func aDeadlineLastsThroughItsDay() throws {
        let calendar = Calendar.current
        let noon = try #require(calendar.date(from: DateComponents(year: 2027, month: 3, day: 31, hour: 12)))
        let next = try #require(calendar.date(from: DateComponents(year: 2027, month: 4, day: 1)))
        var draft = KindDraft(kind: .contractor)
        draft.limited = true
        draft.deadline = noon
        let end = Int(next.timeIntervalSince1970 * 1000) - 1
        #expect(draft.notAfterMs == end)
        // Shown, then published again unchanged: the same moment.
        #expect(KindDraft(kind: .contractor, notAfterMs: end).notAfterMs == end)
        draft.kind = .internal
        #expect(draft.notAfterMs == nil)
    }

    @Test func thePolicyIsProposedFromTheOneInForce() async throws {
        let m = try await joined()
        await m.openManagement()
        let form = try #require(m.management).form
        var draft = PolicyDraft(form)
        let contractor = try #require(form.first { $0.kind == .contractor })
        let methods = try #require(contractor.fields.first { $0.id == "unlock_methods" })
        #expect(draft.shows(methods, of: .contractor))
        draft[.contractor, "unlock_limit"] = [""]
        #expect(!draft.shows(methods, of: .contractor))
        draft[.contractor, "auto_lock"] = ["60"]
        transport.reply(
            "org_propose",
            #"{"ok":{"request":"09","counted":1,"required":2,"declined":0,"sent":false,"rules":[]}}"#)
        let done = await m.propose(draft)
        #expect(done)
        #expect(m.notice?.contains("pas encore envoyée") == true)
        let index = try #require(transport.commands.firstIndex(of: "org_propose"))
        let kinds = try #require(transport.request(index)["kinds"] as? [[String: Any]])
        #expect(kinds.compactMap { $0["kind"] as? String } == ["internal", "contractor", "machine"])
        let values = try #require(kinds[1]["values"] as? [String: [String]])
        #expect(values["auto_lock"] == ["60"])
        #expect(values["export"] == ["1"])
    }

    @Test func anExpiredAccountLeavesWhatItCan() async throws {
        let m = try await joined()
        await m.openManagement()
        let expired = try #require(m.management?.accounts.first { $0.expired })
        transport.reply("org_remove_expired", #"{"ok":{"removed":1,"left":1}}"#)
        let done = await m.removeExpired(expired)
        #expect(done)
        #expect(m.notice?.hasPrefix("Carol retiré de 1 casier.") == true)
        #expect(m.notice?.contains("1 casier garde ce compte") == true)
    }

    @Test func lockingForgetsTheOrganisation() async throws {
        let m = try await joined()
        await m.openManagement()
        transport.reply("lock_all", Replies.done)
        transport.replace("status", Replies.status("locked"))
        await m.lock()
        #expect(m.organisation == nil)
        #expect(m.management == nil)
    }
}
