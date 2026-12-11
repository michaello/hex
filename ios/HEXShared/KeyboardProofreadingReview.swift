import SwiftUI

struct KeyboardProofreadingReview: View {
    let suggestion: DictationProofreadingSuggestion
    let palette: KeyboardChromePalette
    let model: KeyboardViewModel

    var body: some View {
        HStack(spacing: 8) {
            ScrollView(.horizontal) {
                VStack(alignment: .leading, spacing: 1) {
                    Text(suggestion.originalLine)
                        .foregroundStyle(palette.textMuted)
                    Text(suggestion.suggestedLine)
                        .foregroundStyle(palette.textBase)
                }
                .lineLimit(1)
                .font(.system(size: 12))
                .fixedSize(horizontal: true, vertical: false)
            }
            .scrollIndicators(.hidden)

            Button {
                model.onApplyDictationProofreading?()
            } label: {
                Text(verbatim: suggestion.actionTitle)
                    .font(.system(size: 13, weight: .medium))
                    .foregroundStyle(palette.textBase)
                    .padding(.horizontal, 11)
                    .frame(height: 26)
                    .background(palette.chipActiveFill, in: Capsule())
            }
            .buttonStyle(TopBarChipButtonStyle())
            .accessibilityLabel(Text(verbatim: suggestion.actionLabel))

            Button {
                model.onDismissDictationProofreading?()
            } label: {
                Image(systemName: "xmark")
                    .font(.system(size: 11, weight: .medium))
                    .foregroundStyle(palette.textMuted)
                    .frame(width: 26, height: 26)
                    .background(palette.chipIdleFill, in: Circle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Keep original")
        }
    }
}
