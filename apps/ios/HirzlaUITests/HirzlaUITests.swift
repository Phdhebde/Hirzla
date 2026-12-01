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
        field.typeText(text)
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
        XCTAssertTrue(app.navigationBars["Coffre"].waitForExistence(timeout: 30))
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
}
