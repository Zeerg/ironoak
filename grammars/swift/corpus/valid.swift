#if canImport(Foundation)
import Foundation
#endif

/* Outer comment /* nested Swift block comment */ end */

public protocol Service: Sendable {
    associatedtype Output: Sendable
    func execute(request: String) async throws -> Output
}

public actor CacheStore<Key: Hashable & Sendable, Value: Sendable> {
    private var storage: [Key: Value] = [:]

    public init() {}

    public func get(_ key: Key) -> Value? {
        storage[key]
    }

    public func set(_ key: Key, value: Value) {
        storage[key] = value
    }
}

public struct Client: Service {
    public typealias Output = String

    let baseURL: String
    let timeout: Double = 0x1.ep+2

    public init(baseURL: String) {
        self.baseURL = baseURL
    }

    @inlinable
    public func execute(request: String) async throws -> String {
        guard !request.isEmpty else {
            throw URLError(.badURL)
        }
        let pattern = #/^[a-z0-9_/-]+$/#
        let raw = #"Raw "quoted" path: \#(request)"#
        let doc = """
            URL: \(baseURL)/\(request)
            Raw: \(raw)
            """
        let parts = [request, doc].map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
        let `default` = parts.first ?? ""
        return `default`
    }
}
