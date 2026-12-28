import Foundation
import Synchronization

@testable import Hirzla

/// A core that answers from a script: each command name maps to the JSON of its reply.
final class FakeTransport: CoreTransport {
    struct State {
        var replies: [String: [String]] = [:]
        var requests: [Data] = []
    }

    let state = Mutex(State())

    /// Queues `json` as the next reply to `command`; the last one queued repeats.
    func reply(_ command: String, _ json: String) {
        state.withLock { $0.replies[command, default: []].append(json) }
    }

    /// Replaces every reply queued for `command` by `json`.
    func replace(_ command: String, _ json: String) {
        state.withLock { $0.replies[command] = [json] }
    }

    var commands: [String] {
        let all = state.withLock { $0.requests }
        return all.compactMap { Self.object($0)["cmd"] as? String }
    }

    func request(_ index: Int) -> [String: Any] {
        Self.object(state.withLock { $0.requests[index] })
    }

    private static func object(_ data: Data) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
    }

    func roundTrip(_ request: inout Data) -> Data {
        let command = Self.object(request)["cmd"] as? String ?? ""
        let copy = Data(request)
        let reply = state.withLock { s -> String in
            s.requests.append(copy)
            guard var queue = s.replies[command], let first = queue.first else {
                return #"{"error":{"code":"invalid","message":"Commande non reconnue."}}"#
            }
            if queue.count > 1 { queue.removeFirst() }
            s.replies[command] = queue
            return first
        }
        request.wipe()
        return Data(reply.utf8)
    }
}

/// Keeps what would have been copied.
@MainActor
final class FakeClipboard: Clipboard {
    var copied: [(String, Int)] = []

    func copy(_ value: String, clearAfter seconds: Int) {
        copied.append((value, seconds))
    }
}

/// Keeps what would have been opened.
@MainActor
final class FakeBrowser: Browser {
    var opened: [URL] = []
    var works = true

    func open(_ address: URL) async -> Bool {
        opened.append(address)
        return works
    }
}

struct FakeBiometry: Biometry {
    var enrolled: String?
    func name() -> String? { enrolled }
}

/// A clock the tests move.
final class Clock: Sendable {
    private let current = Mutex(Date(timeIntervalSince1970: 1_000_000))
    var now: Date { current.withLock { $0 } }
    func advance(_ seconds: TimeInterval) { current.withLock { $0 += seconds } }
}

enum Replies {
    static func status(
        _ state: String, biometrics: Bool = false, canEnrol: Bool = false, autoLock: Int = 300,
        joined: Bool = false, alias: String = "principal", vaults: Int = 1
    ) -> String {
        #"{"ok":{"state":"\#(state)","biometrics":\#(biometrics),"can_enrol_biometrics":\#(canEnrol),"clipboard_clear_s":30,"auto_lock_s":\#(autoLock),"joined":\#(joined),"alias":"\#(alias)","vaults":\#(vaults)}}"#
    }

    static let vaults =
        #"{"ok":[{"id":"aa","alias":"principal","default":true,"active":true,"state":"unlocked"},{"id":"bb","alias":"Travail","default":false,"active":false,"state":"locked"}]}"#

    static let done = #"{"ok":null}"#
    static let entries =
        #"{"ok":[{"locker":"aa","id":"01","title":"Banque","username":"alice","hosts":["banque.example"],"favorite":true}]}"#

    static func error(_ code: String, _ message: String = "Refusé.") -> String {
        #"{"error":{"code":"\#(code)","message":"\#(message)","retry_after_s":null}}"#
    }
}
