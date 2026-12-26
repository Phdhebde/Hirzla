import Foundation
import LocalAuthentication
import UIKit
import UniformTypeIdentifiers

/// The pasteboard, behind a protocol for the tests.
@MainActor
protocol Clipboard: AnyObject {
    /// Copies `value`, kept on this device only and erased after `seconds`.
    func copy(_ value: String, clearAfter seconds: Int)
}

/// The system pasteboard (ADR 0090 § 6): `localOnly` keeps the value out of Universal
/// Clipboard, `expirationDate` has the system erase it after the vault's delay.
@MainActor
final class SystemClipboard: Clipboard {
    func copy(_ value: String, clearAfter seconds: Int) {
        UIPasteboard.general.setItems(
            [[UTType.utf8PlainText.identifier: value]],
            options: [
                .localOnly: true,
                .expirationDate: Date().addingTimeInterval(TimeInterval(max(seconds, 1))),
            ])
    }
}

/// The default browser, behind a protocol for the tests.
@MainActor
protocol Browser: AnyObject {
    /// Opens `address`; `false` when the system refuses.
    func open(_ address: URL) async -> Bool
}

/// Opening a site is the browser's doing: the application makes no network call.
@MainActor
final class SystemBrowser: Browser {
    func open(_ address: URL) async -> Bool {
        await UIApplication.shared.open(address)
    }
}

/// Which biometrics this device offers, behind a protocol for the tests.
protocol Biometry: Sendable {
    /// « Face ID », « Touch ID » or « Optic ID » when enrolled, `nil` otherwise.
    func name() -> String?
}

/// `LAContext`: only asks whether biometrics are enrolled. The gesture itself is asked by the
/// keychain when the core reads the item (ADR 0090 § 4).
struct SystemBiometry: Biometry {
    func name() -> String? {
        let context = LAContext()
        var error: NSError?
        guard context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error)
        else { return nil }
        switch context.biometryType {
        case .faceID: return "Face ID"
        case .touchID: return "Touch ID"
        case .opticID: return "Optic ID"
        default: return nil
        }
    }
}

/// Where the vault lives.
enum DataDirectory {
    /// `Library/Application Support/Hirzla`: excluded from backups (the vault never leaves the
    /// device, ADR 0090 § 6), and readable only while the device is unlocked
    /// (`NSFileProtectionComplete`, inherited by the files created in it).
    static func standard() throws -> URL {
        let base = try FileManager.default.url(
            for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        return try prepare(base.appendingPathComponent("Hirzla", isDirectory: true))
    }

    /// A fresh directory for one run of the interface tests (debug builds only).
    static func temporary() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("hirzla-\(UUID().uuidString)", isDirectory: true)
        return try prepare(dir)
    }

    private static func prepare(_ dir: URL) throws -> URL {
        var dir = dir
        try FileManager.default.createDirectory(
            at: dir, withIntermediateDirectories: true,
            attributes: [.protectionKey: FileProtectionType.complete, .posixPermissions: 0o700])
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        try dir.setResourceValues(values)
        return dir
    }
}
