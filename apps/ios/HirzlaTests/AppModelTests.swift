import Foundation
import Testing

@testable import Hirzla

/// The interface's state machine, against a scripted core.
@MainActor
@Suite struct AppModelTests {
    let transport = FakeTransport()
    let clipboard = FakeClipboard()
    let clock = Clock()

    func model(biometry: String? = nil) -> AppModel {
        let clock = self.clock
        return AppModel(
            core: Core(transport: transport), clipboard: clipboard,
            biometry: FakeBiometry(enrolled: biometry), now: { clock.now })
    }

    @Test func startShowsTheStateOfTheVault() async {
        transport.reply("start", Replies.done)
        transport.reply("status", Replies.status("absent"))
        let m = model()
        await m.start(directory: URL(fileURLWithPath: "/tmp/x"))
        #expect(m.phase == .absent)
        #expect(transport.commands == ["start", "status"])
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
        transport.reply("lock", Replies.done)
        let m = model()
        await m.refresh()
        // Back within the delay: still open.
        m.didEnterBackground()
        clock.advance(30)
        await m.didBecomeActive()
        #expect(!transport.commands.contains("lock"))
        // Away longer than the delay: locked.
        transport.replace("status", Replies.status("locked"))
        m.didEnterBackground()
        clock.advance(61)
        await m.didBecomeActive()
        #expect(transport.commands.contains("lock"))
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
}
