import XCTest

/// The application end to end, in the simulator: a fresh vault in a temporary directory for
/// each launch (`-hirzla-ui-test`, debug builds only).
@MainActor
final class HirzlaUITests: XCTestCase {
    private let master = "Mot-de-passe-de-l-interface-3c7a"
    private var app: XCUIApplication!

    override func setUp() async throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchArguments = ["-hirzla-ui-test"]
        app.launch()
    }

    private func type(_ text: String, into identifier: String) {
        let field = app.descendants(matching: .any)[identifier].firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10), "\(identifier) missing")
        field.tap()
        // Switching from the text keyboard to the secure one takes a moment: typing before the
        // field has the focus loses characters.
        let focused = NSPredicate(format: "hasKeyboardFocus == true")
        _ = XCTWaiter.wait(for: [XCTNSPredicateExpectation(predicate: focused, object: field)], timeout: 5)
        field.typeText(text)
        // A secure field shows one bullet per character: nothing was lost (see NewVaultView).
        guard field.elementType == .secureTextField else { return }
        XCTAssertEqual((field.value as? String)?.count, text.count, "\(identifier): characters lost")
    }

    private func tap(_ identifier: String) {
        let element = app.descendants(matching: .any)[identifier].firstMatch
        XCTAssertTrue(element.waitForExistence(timeout: 10), "\(identifier) missing")
        element.tap()
    }

    private func createVault() {
        type(master, into: "create.password")
        type(master, into: "create.confirmation")
        tap("create.submit")
        XCTAssertTrue(app.buttons["vault.add"].waitForExistence(timeout: 30))
    }

    func testCreateAddRevealLockAndUnlock() {
        createVault()

        tap("vault.add")
        type("Serveur de fichiers", into: "form.title")
        type("operateur", into: "form.username")
        type("Pa55-du-serveur", into: "form.password")
        tap("form.save")

        let row = app.descendants(matching: .any)["entry.Serveur de fichiers"].firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 10))
        row.tap()
        XCTAssertFalse(app.staticTexts["Pa55-du-serveur"].exists, "the password is masked")
        tap("detail.reveal")
        XCTAssertTrue(app.staticTexts["Pa55-du-serveur"].waitForExistence(timeout: 10))

        app.navigationBars.buttons.element(boundBy: 0).tap()
        tap("vault.lock")
        XCTAssertTrue(app.staticTexts["Le coffre est verrouillé."].waitForExistence(timeout: 10))

        type("pas le bon", into: "unlock.password")
        tap("unlock.submit")
        let message = app.descendants(matching: .any)["message"].firstMatch
        XCTAssertTrue(message.waitForExistence(timeout: 30))

        type(master, into: "unlock.password")
        tap("unlock.submit")
        XCTAssertTrue(row.waitForExistence(timeout: 30))
    }

    func testAShortMasterPasswordIsRefused() {
        type("court", into: "create.password")
        type("court", into: "create.confirmation")
        tap("create.submit")
        let message = app.descendants(matching: .any)["message"].firstMatch
        XCTAssertTrue(message.waitForExistence(timeout: 10))
        XCTAssertTrue(message.label.contains("12 caractères"))
    }

    func testTheGeneratorFillsThePassword() {
        createVault()
        tap("vault.add")
        type("Généré", into: "form.title")
        tap("form.generate")
        tap("form.save")
        XCTAssertTrue(app.descendants(matching: .any)["entry.Généré"].firstMatch.waitForExistence(timeout: 10))
    }

    func testOneMoreVaultIsCreatedAndSelected() {
        createVault()
        tap("vault.switcher")
        tap("switcher.new")
        type("Mot-de-passe-du-travail-91", into: "newvault.password")
        type("Mot-de-passe-du-travail-91", into: "newvault.confirmation")
        type("Travail", into: "newvault.alias")
        tap("newvault.create")
        // The new vault is the active one, locked, named on the lock screen.
        let alias = app.staticTexts["unlock.alias"]
        XCTAssertTrue(alias.waitForExistence(timeout: 30))
        XCTAssertEqual(alias.label, "Travail")
        type("Mot-de-passe-du-travail-91", into: "unlock.password")
        tap("unlock.submit")
        XCTAssertTrue(app.buttons["vault.add"].waitForExistence(timeout: 30))
        // Back to the first vault, still open.
        tap("vault.switcher")
        // The items of a menu carry their label, not the identifier of their button.
        let first = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'principal'")).firstMatch
        XCTAssertTrue(first.waitForExistence(timeout: 10))
        first.tap()
        XCTAssertTrue(app.buttons["vault.add"].waitForExistence(timeout: 10))
    }

    func testTheJoinFlowRefusesABadLink() {
        tap("create.join")
        type("pas un lien", into: "enrol.link")
        tap("enrol.start")
        let message = app.descendants(matching: .any)["message"].firstMatch
        XCTAssertTrue(message.waitForExistence(timeout: 15))
        tap("enrol.cancel")
        XCTAssertTrue(app.buttons["create.submit"].waitForExistence(timeout: 10))
    }
}
