//! A second reading of an English Cohere pause with a little following audio.
//! Only the punctuation is evidence. The extra words belong to the next
//! chunk and may themselves be incomplete or hallucinated.

use crate::transcription::models::{TranscriptionModelId, TranscriptionSelection};

pub(super) const LOOKAHEAD: usize = 24_000; // 1.5 seconds at 16 kHz

pub(super) fn enabled(selection: &TranscriptionSelection) -> bool {
    selection.language == "en"
        && matches!(
            selection.model,
            TranscriptionModelId::CohereTranscribe2 | TranscriptionModelId::CohereTranscribe2Nano
        )
}

pub(super) struct Period {
    index: usize,
    before: [String; 2],
    after: String,
    comma: bool,
}

fn word(token: &str) -> &str {
    token.trim_matches(|c: char| c.is_ascii_punctuation())
}

fn ending(text: &str) -> Option<[&str; 2]> {
    let mut words = text.split_whitespace().rev();
    let token = words.next()?;
    let last = token.strip_suffix('.')?;
    // Skip initials, abbreviations with internal dots, numbers and ellipses.
    if !last.bytes().all(|b| b.is_ascii_alphabetic())
        || !crate::dictation::english_casing::ends_prose_sentence(token, false)
    {
        return None;
    }
    Some([word(words.next()?), last])
}

impl Period {
    pub(super) fn check(
        index: usize,
        text: &str,
        decode: impl FnOnce() -> Option<String>,
    ) -> Option<Self> {
        let before = ending(text)?;
        let context = decode()?;
        let mut extended = context.split_whitespace();
        let mut boundary = "";
        for token in text.split_whitespace() {
            boundary = extended.next()?;
            if !word(token).eq_ignore_ascii_case(word(boundary)) {
                return None;
            }
        }
        let comma = boundary.ends_with(',');
        if !boundary
            .strip_suffix(',')
            .unwrap_or(boundary)
            .eq_ignore_ascii_case(before[1])
        {
            return None;
        }
        let after = word(extended.next()?);
        if after.is_empty() || after.eq_ignore_ascii_case(before[1]) {
            return None;
        }
        Some(Self {
            index,
            before: before.map(str::to_owned),
            after: after.into(),
            comma,
        })
    }

    // Question repair may have combined several pieces into the first slot
    // and cleared the rest. Match both sides again on the final transcripts.
    pub(super) fn apply(self, pieces: &mut [String], tail: &str) {
        if self.index >= pieces.len() {
            return;
        }
        let (left, right) = pieces.split_at_mut(self.index + 1);
        let next = right.first().map_or(tail, String::as_str);
        let Some(first) = next.split_whitespace().next() else {
            return;
        };
        let Some(previous) = left.iter_mut().rev().find(|s| !s.is_empty()) else {
            return;
        };
        if self.after.eq_ignore_ascii_case(word(first))
            && ending(previous).is_some_and(|end| end == self.before)
        {
            previous.pop();
            if self.comma {
                previous.push(',');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_revises_the_period_when_both_sides_agree() {
        for (context, next, expected) in [
            ("Try another API call.", "API request.", "Try another"),
            ("Try another, uh, option.", "Uh, option.", "Try another,"),
            ("Try another. Then go.", "Then go.", "Try another."),
            ("Try a different API.", "API request.", "Try another."),
            ("Try another API.", "Then go.", "Try another."),
            ("Try another", "API request.", "Try another."),
            ("Try another another time.", "Another time.", "Try another."),
        ] {
            let mut pieces = ["Try another.".to_owned()];
            if let Some(period) = Period::check(0, &pieces[0], || Some(context.into())) {
                period.apply(&mut pieces, next);
            }
            assert_eq!(pieces[0], expected);
        }
    }

    #[test]
    fn rechecks_the_end_of_a_merged_question_window() {
        let evidence =
            || Period::check(1, "Try another.", || Some("Try another sample.".into())).unwrap();
        let mut pieces = ["Done? Try another.".into(), String::new(), "Sample.".into()];
        evidence().apply(&mut pieces, "");
        assert_eq!(pieces[0], "Done? Try another");
        pieces[0] = "Done? Something else.".into();
        evidence().apply(&mut pieces, "");
        assert_eq!(pieces[0], "Done? Something else.");
    }

    #[test]
    fn avoids_unnecessary_decodes_and_keeps_the_original_on_failure() {
        for text in [
            "All done?",
            "Wait...",
            "In the U.S.",
            "Ask Mr.",
            "Books etc.",
            "Chapter 3.",
            "Go.",
            "no stop",
        ] {
            assert!(Period::check(0, text, || panic!("unnecessary decode")).is_none());
        }
        assert!(Period::check(0, "Try another.", || None).is_none());
    }
}
