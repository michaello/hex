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
    var copiesSuggestion = false

    var actionTitle: String {
        copiesSuggestion ? String(localized: "Copy") : String(localized: "Use")
    }

    var actionLabel: String {
        copiesSuggestion ? String(localized: "Copy suggestion") : String(localized: "Use suggestion")
    }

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

    enum InsertionCoverage {
        case complete
        case suffixOnly
    }

    /// Some hosts expose only the cursor's sentence. A matching suffix can anchor a
    /// suggestion for copying, but replacing requires the whole insertion.
    func coverage(of insertion: String, following previous: Self) -> InsertionCoverage? {
        guard self != previous, document != nil, document == previous.document, selection.isEmpty,
              after == previous.after, !before.isEmpty else { return nil }
        let replaceable = insertion.drop(while: \.isWhitespace)
        guard !replaceable.isEmpty else { return nil }
        if before.hasSuffix(replaceable) {
            let preceding = before.dropLast(replaceable.count)
            let expected = previous.before + insertion.prefix(while: \.isWhitespace)
            return expected.hasSuffix(preceding) ? .complete : nil
        }
        return replaceable.hasSuffix(before) ? .suffixOnly : nil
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
