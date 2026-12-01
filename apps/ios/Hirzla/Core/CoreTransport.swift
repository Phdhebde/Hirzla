import Foundation
import HirzlaCore

/// Carries one JSON command to the core and brings back its JSON reply (ADR 0090 § 3).
///
/// Implementations block: call them off the main thread.
protocol CoreTransport: Sendable {
    /// Sends `request` and returns the reply. `request` is erased before returning.
    func roundTrip(_ request: inout Data) -> Data
}

/// The core of this process, through the two C functions of `hirzla.h`.
struct FFITransport: CoreTransport {
    func roundTrip(_ request: inout Data) -> Data {
        let buffer = request.withUnsafeBytes { raw in
            hirzla_call(raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
        defer { hirzla_buffer_free(buffer) }
        request.wipe()
        guard let pointer = buffer.ptr, buffer.len > 0 else { return Data() }
        return Data(bytes: pointer, count: Int(buffer.len))
    }
}

extension Data {
    /// Overwrites the bytes with zeros. A `Data` shares its storage until written: wipe every
    /// copy that held a secret.
    mutating func wipe() {
        guard !isEmpty else { return }
        resetBytes(in: startIndex..<endIndex)
    }
}
