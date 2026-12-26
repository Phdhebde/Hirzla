import Foundation
import Testing

@testable import Hirzla

/// The interface's state machine, against a scripted core.
@MainActor
@Suite struct AppModelTests {
    let transport = FakeTransport()
    let clipboard = FakeClipboard()
    let browser = FakeBrowser()
    let clock = Clock()

    func model(biometry: String? = nil) -> AppModel {
        let clock = self.clock
        return AppModel(
            core: Core(transport: transport), clipboard: clipboard, browser: browser,
            biometry: FakeBiometry(enrolled: biometry), now: { clock.now })
    }

    @Test func startShowsTheStateOfTheVault() async {
        transport.reply("start", Replies.done)
        transport.reply("status", Replies.status("absent"))
        let m = model()
        await m.start(directory: URL(fileURLWithPath: "/tmp/x"))
        #expect(m.phase == .absent)
        #expect(transport.commands == ["start", "status", "list_vaults"])
        #expect(transport.request(0)["dir"] as? String == "/tmp/x")
    }

    @Test func aCoreThatCannotStartIsShown() async {
        transport.reply("start", Replies.error("core", "Le noyau n'a pas démarré."))
        let m = model()
        await m.start(directory: URL(fileURLWithPath: "/tmp/x"))
        #expect(m.phase == .failed("Le noyau n'a pas démarré."))
    }

    @Test func unlockingLoadsTheList() async {
        transport.reply("status", Replies.status("locked"))
        transport.reply("status", Replies.status("unlocked"))
        transport.reply("unlock", Replies.done)
        transport.reply("list", Replies.entries)
        let m = model()
        await m.refresh()
        #expect(m.phase == .locked)
        await m.unlock(password: "Mot-de-passe-maître-long")
        #expect(m.phase == .unlocked)
        #expect(m.entries.map(\.title) == ["Banque"])
        #expect(m.message == nil)
    }

    @Test func aWrongPasswordLeavesTheVaultLockedWithAMessage() async {
        transport.reply("status", Replies.status("locked"))
        transport.reply("unlock", Replies.error("unlock_failed", "Mot de passe maître incorrect."))
        let m = model()
        await m.refresh()
        await m.unlock(password: "faux")
        #expect(m.phase == .locked)
        #expect(m.message == "Mot de passe maître incorrect.")
    }

    @Test func biometricsAreOfferedOnlyWhenEnrolledInTheVaultAndOnTheDevice() async {
        transport.reply("status", Replies.status("locked", biometrics: true))
        let withFaceID = model(biometry: "Face ID")
        await withFaceID.refresh()
        #expect(withFaceID.canUnlockWithBiometrics)
        let without = model(biometry: nil)
        await without.refresh()
        #expect(!without.canUnlockWithBiometrics)
    }

    @Test func theVaultLocksOnReturnAfterTheAutomaticLockDelay() async {
        transport.reply("status", Replies.status("unlocked", autoLock: 60))
        transport.reply("list", Replies.entries)
        transport.reply("lock_all", Replies.done)
        let m = model()
        await m.refresh()
        // Back within the delay: still open.
        m.didEnterBackground()
        clock.advance(30)
        await m.didBecomeActive()
        #expect(!transport.commands.contains("lock_all"))
        // Away longer than the delay: locked.
        transport.replace("status", Replies.status("locked"))
        m.didEnterBackground()
        clock.advance(61)
        await m.didBecomeActive()
        // Every vault is locked, not only the active one.
        #expect(transport.commands.contains("lock_all"))
        #expect(m.phase == .locked)
        #expect(m.entries.isEmpty)
    }

    @Test func copyingUsesTheVaultsClearingDelay() async {
        transport.reply("status", Replies.status("unlocked"))
        transport.reply("list", Replies.entries)
        transport.reply("reveal", #"{"ok":"s3cr3t"}"#)
        let m = model()
        await m.refresh()
        let copied = await m.copy(m.entries[0], .password)
        #expect(copied)
        #expect(clipboard.copied.count == 1)
        #expect(clipboard.copied[0] == ("s3cr3t", 30))
    }

    @Test func aSiteOpensTheAddressOfTheVault() async {
        transport.reply("status", Replies.status("unlocked"))
        transport.reply("list", Replies.entries)
        transport.reply("web_address", #"{"ok":"https://banque.example/connexion"}"#)
        let m = model()
        await m.refresh()
        await m.openSite(m.entries[0], host: "banque.example")
        #expect(browser.opened.map(\.absoluteString) == ["https://banque.example/connexion"])
        #expect(m.message == nil)
    }

    @Test func aSiteWithoutAWebAddressOpensNothing() async {
        let entry = SecretEntry(
            locker: "aa", id: "01", title: "t", username: nil, hosts: ["banque.example"], favorite: false)
        transport.reply("web_address", Replies.error("no_web_address", "Aucune adresse."))
        transport.reply("web_address", #"{"ok":"file:///etc/passwd"}"#)
        let m = model()
        await m.openSite(entry, host: "banque.example")
        #expect(m.message == "Aucune adresse.")
        await m.openSite(entry, host: "banque.example")
        #expect(m.message == "Le navigateur n'a pas pu être ouvert.")
        #expect(browser.opened.isEmpty)
    }

    @Test func aLockedRefusalReturnsToTheLockScreen() async {
        transport.reply("status", Replies.status("unlocked"))
        transport.reply("list", Replies.entries)
        transport.reply("reveal", Replies.error("locked", "Le coffre est verrouillé."))
        let m = model()
        await m.refresh()
        let value = await m.reveal(m.entries[0], .password)
        #expect(value == nil)
        #expect(m.phase == .locked)
        #expect(m.entries.isEmpty)
    }

    @Test func aLoginWithoutTitleIsNotSent() async {
        let m = model()
        let saved = await m.save(LoginDraft(title: "  "))
        #expect(!saved)
        #expect(m.message == "Le titre est obligatoire.")
        #expect(transport.commands.isEmpty)
    }

    @Test func aSecretWithoutTotpShowsNoBanner() async {
        transport.reply("totp", Replies.error("not_found", "Ce secret n'a pas de code TOTP."))
        let m = model()
        let entry = SecretEntry(locker: "aa", id: "01", title: "t", username: nil, hosts: [], favorite: false)
        let code = await m.totp(entry)
        #expect(code == nil)
        #expect(m.message == nil)
    }

    @Test func theVaultsAreListedAndOneIsSelected() async {
        transport.reply("status", Replies.status("unlocked", vaults: 2))
        transport.reply("list_vaults", Replies.vaults)
        transport.reply("list", Replies.entries)
        transport.reply("select_vault", Replies.done)
        let m = model()
        await m.refresh()
        #expect(m.vaults.map(\.alias) == ["principal", "Travail"])
        transport.replace("status", Replies.status("locked", alias: "Travail", vaults: 2))
        await m.select(m.vaults[1])
        #expect(transport.request(transport.commands.firstIndex(of: "select_vault")!)["vault"] as? String == "bb")
        #expect(m.phase == .locked)
        #expect(m.status?.alias == "Travail")
        // Selecting the active vault sends nothing.
        let before = transport.commands.count
        await m.select(VaultInfo(id: "bb", alias: "Travail", default: false, active: true, state: "locked"))
        #expect(transport.commands.count == before)
    }

    @Test func erasingAVaultShowsTheOtherOne() async {
        transport.reply("status", Replies.status("unlocked", alias: "Travail", vaults: 2))
        transport.reply("status", Replies.status("unlocked", alias: "principal", vaults: 1))
        transport.reply("list_vaults", Replies.vaults)
        transport.reply("list", Replies.entries)
        transport.reply("erase_vault", Replies.done)
        let m = model()
        await m.refresh()
        let done = await m.eraseVault(password: "Mot-de-passe-maître-long")
        #expect(done)
        let erase = transport.request(transport.commands.firstIndex(of: "erase_vault")!)
        #expect(erase["password"] as? String == "Mot-de-passe-maître-long")
        #expect(m.status?.alias == "principal")
        #expect(m.phase == .unlocked)
        #expect(m.message == nil)
    }

    @Test func aRefusedErasureKeepsTheSheetThenShowsTheVaultLocked() async {
        transport.reply("status", Replies.status("unlocked", alias: "Travail", vaults: 2))
        transport.reply("status", Replies.status("locked", alias: "Travail", vaults: 2))
        transport.reply("list_vaults", Replies.vaults)
        transport.reply("list", Replies.entries)
        transport.reply("erase_vault", Replies.error("unlock_failed", "Mot de passe maître incorrect."))
        let m = model(biometry: "Face ID")
        await m.refresh()
        let done = await m.eraseVault(password: nil)
        #expect(!done)
        let erase = transport.request(transport.commands.firstIndex(of: "erase_vault")!)
        #expect(erase["password"] is NSNull)
        // The sheet stays: the state is not read yet, the refusal says nothing was erased.
        #expect(m.phase == .unlocked)
        #expect(m.message == "Mot de passe maître incorrect. Rien n'a été supprimé.")
        // Closed: the vault the confirmation locked is shown locked, the message kept.
        await m.erasureClosed()
        #expect(m.phase == .locked)
        #expect(m.message == "Mot de passe maître incorrect. Rien n'a été supprimé.")
    }

    @Test func oneMoreVaultNeedsAName() async {
        let m = model()
        let done = await m.createAnother(alias: "  ", password: "x", confirmation: "x")
        #expect(!done)
        #expect(m.message == "Donnez un nom au coffre.")
        #expect(transport.commands.isEmpty)
    }

    @Test func theEnrolmentGoesThroughItsFourSteps() async {
        transport.reply("enrol_start", #"{"ok":"K7Q2-9XPM"}"#)
        transport.reply("enrol_wait", #"{"ok":null}"#)
        transport.reply("enrol_finish", Replies.done)
        transport.reply("status", Replies.status("unlocked", joined: true))
        transport.reply("list_vaults", Replies.vaults)
        transport.reply("list", Replies.entries)
        let m = model()
        await m.enrolStart(link: "  hirzla-invitation:abc \n", alias: nil)
        #expect(m.enrolment == .code("K7Q2-9XPM"))
        #expect(transport.request(0)["link"] as? String == "hirzla-invitation:abc")
        await m.enrolPoll()
        #expect(m.enrolment == .code("K7Q2-9XPM"))
        transport.replace("enrol_wait", #"{"ok":"SHA-256 12:34"}"#)
        await m.enrolPoll()
        #expect(m.enrolment == .compare(fingerprint: "SHA-256 12:34"))
        m.enrolConfirm()
        #expect(m.enrolment == .password(fingerprint: "SHA-256 12:34"))
        let done = await m.enrolFinish(password: "Mot-de-passe-long-iphone", confirmation: "Mot-de-passe-long-iphone")
        #expect(done)
        #expect(m.enrolment == nil)
        let finish = transport.request(transport.commands.firstIndex(of: "enrol_finish")!)
        #expect(finish["fingerprint"] as? String == "SHA-256 12:34")
        #expect(m.status?.joined == true)
        #expect(m.syncedAt != nil)
    }

    @Test func aJoinedVaultSynchronisesOnReturnButNotALockedOne() async {
        transport.reply("status", Replies.status("unlocked", joined: true))
        transport.reply("list", Replies.entries)
        transport.reply("server_sync", #"{"ok":2}"#)
        let m = model()
        await m.refresh()
        m.didEnterBackground()
        await m.didBecomeActive()
        #expect(transport.commands.contains("server_sync"))
        let syncs = transport.commands.filter { $0 == "server_sync" }.count
        transport.replace("status", Replies.status("locked", joined: true))
        await m.refresh()
        await m.sync()
        #expect(transport.commands.filter { $0 == "server_sync" }.count == syncs)
    }
}
