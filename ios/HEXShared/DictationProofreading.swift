import Foundation

nonisolated struct DictationProofreadingSettings {
    private static let key = "experiments.dictationProofreading"
    private let defaults: UserDefaults?

    init(defaults: UserDefaults? = KeyboardBridge.sharedDefaults) {
        self.defaults = defaults
    }

    var isEnabled: Bool {
        get { defaults?.bool(forKey: Self.key) ?? false }
        nonmutating set { defaults?.set(newValue, forKey: Self.key) }
    }
}

struct DictationProofreadingSuggestion: Equatable {
    let original: String
    let suggested: String

    var originalLine: String {
        let text = original.components(separatedBy: .newlines).joined(separator: " ")
        return String(localized: "Dictated: \(text)")
    }

    var suggestedLine: String {
        let text = suggested.components(separatedBy: .newlines).joined(separator: " ")
        return String(localized: "Suggested: \(text)")
    }
}

/// A snapshot of the host's text and cursor, checked again before any replacement.
struct DictationProofreadingContext: Equatable {
    let document: UUID?
    let before: String
    let after: String
    let selection: String

    @MainActor
    init(target: any KeyboardTextTarget) {
        document = target.documentIdentifier
        before = target.documentContextBeforeInput ?? ""
        after = target.documentContextAfterInput ?? ""
        selection = target.selectedText ?? ""
    }

    /// Hosts can expose a smaller window after insert, including only the current sentence.
    /// Require the whole insertion and all available neighboring text to match.
    func containsInsertion(_ insertion: String, following previous: Self) -> Bool {
        let replaceable = insertion.drop(while: \.isWhitespace)
        guard self != previous, document != nil, document == previous.document, selection.isEmpty,
              after == previous.after, !replaceable.isEmpty, before.hasSuffix(replaceable) else { return false }
        let preceding = before.dropLast(replaceable.count)
        let expected = previous.before + insertion.prefix(while: \.isWhitespace)
        return expected.hasSuffix(preceding)
    }

    @MainActor
    func replace(_ original: String, with suggestion: String, in target: any KeyboardTextTarget) -> String? {
        let replaceable = original.drop(while: \.isWhitespace)
        guard !replaceable.isEmpty, Self(target: target) == self, before.hasSuffix(replaceable) else { return nil }
        let trailing = original.reversed().prefix(while: \.isWhitespace).reversed()
        let replacement = suggestion + String(trailing)
        for _ in replaceable { target.deleteBackward() }
        target.insertText(replacement)
        return replacement
    }
}
