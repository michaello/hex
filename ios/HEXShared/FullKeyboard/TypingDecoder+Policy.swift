import Foundation

extension TypingDecoder {
    /// Nats of additional evidence relative to the model's tuned operating point.
    /// Short tokens carry little spelling evidence and often stand for abbreviations.
    /// The candidate ranking stays independent of this threshold.
    func correctionMargin(_ base: Double, length: Int, accentOnly: Bool = false) -> Double {
        guard correctionStrength > 0 else { return .infinity }
        guard correctionStrength < 75 else {
            return max(base * 0.4, base - Double(min(100, correctionStrength) - 75) / 20)
        }
        let caution = Double(75 - correctionStrength) / 50
        if accentOnly { return base + caution * 2 }
        let extra: Double
        switch length {
        case ...3: extra = 32
        case 4: extra = 14
        default: extra = 6
        }
        return base + caution * extra
    }

    /// Near ties still appear in the strip. Require a clear winner before replacing.
    func hasClearWinner(_ ranked: [Reading]) -> Bool {
        guard correctionStrength < 75, ranked.count > 1 else { return true }
        return ranked[1].cost - ranked[0].cost >= Double(75 - correctionStrength) / 25
    }

    /// Geometric centres, not Gaussian means: a learned offset must not turn a precise
    /// literal into evidence for another word. Missing or stale tap sequences do not count.
    static func areCentered(_ taps: [CGPoint], on word: String, keys: Keys) -> Bool {
        guard !taps.isEmpty, taps.count == word.count else { return false }
        return zip(taps, word.lowercased()).allSatisfy { tap, letter in
            guard let center = keys.centres[letter] else { return false }
            return hypot(tap.x - center.x, tap.y - center.y) <= 0.01
        }
    }

    /// Whether every tap of `word` lands nearer its own geometric key centre than any other
    /// key's and within `maxPitch` normalised key pitches of that centre.
    static func arePrecise(_ taps: [CGPoint], on word: String, keys: Keys, maxPitch: Double) -> Bool {
        guard !taps.isEmpty, taps.count == word.count, keys.pitch.width > 0, keys.pitch.height > 0 else { return false }
        let limitSq = maxPitch * maxPitch
        let pw = Double(keys.pitch.width), ph = Double(keys.pitch.height)
        for (tap, letter) in zip(taps, word.lowercased()) {
            guard let center = keys.centres[letter] else { return false }
            let dx = Double(tap.x - center.x) / pw
            let dy = Double(tap.y - center.y) / ph
            let distSq = dx * dx + dy * dy
            guard distSq <= limitSq else { return false }
            for (other, otherCenter) in keys.centres where other != letter {
                let odx = Double(tap.x - otherCenter.x) / pw
                let ody = Double(tap.y - otherCenter.y) / ph
                if odx * odx + ody * ody <= distSq { return false }
            }
        }
        return true
    }

    /// Keep the seven-nat wall except for a single spatially ambiguous substitution with
    /// strong explicit left context. Edits, short words, unknown pairs and exact taps keep it.
    func contextualMargin(
        _ margin: Double, typed: String, reading: String, previous: String?, literalLM: Double,
        costs: [[Double]], taps: [CGPoint], keys: Keys
    ) -> Double {
        guard model.language == "en", typed.count >= 3, reading.count == typed.count,
              let previous, model.hasPair(previous, reading),
              let candidateLM = model.cost(of: reading, after: previous), literalLM - candidateLM >= 3,
              let literal = model.encode(typed), let candidate = model.encode(reading),
              !Self.areCentered(taps, on: typed, keys: keys) else { return margin }
        let differences = literal.indices.filter { literal[$0] != candidate[$0] }
        guard differences.count == 1, let changed = differences.first,
              costs[changed][Int(candidate[changed])] - costs[changed][Int(literal[changed])] <= 1.5 else { return margin }
        return min(margin, parameters.contextualValidMargin)
    }
}
