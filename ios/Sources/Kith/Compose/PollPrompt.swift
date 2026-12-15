import KithCore
import SwiftUI

private let minAnswers = 2
private let maxAnswers = 20

struct PollPrompt: View {
    let state: AppState
    let composer: ComposerModel
    let question: String
    let edited: (id: MessageId, poll: Poll)?
    let onClosed: () -> Void
    @State private var asked = ""
    @State private var answers: [String] = []
    @State private var several = false
    @State private var hidden = false
    @State private var ready = false

    private var filled: [String] {
        answers.map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }.filter { !$0.isEmpty }
    }

    var body: some View {
        let text = asked.trimmingCharacters(in: .whitespacesAndNewlines)
        Prompt(
            edited == nil ? "Create a poll" : "Edit the poll",
            accept: edited == nil ? "Create poll" : "Save",
            hint: edited == nil
                ? "Everyone in the room can vote and change their vote until you end the poll."
                : "Votes that are already in can get lost when you change the answers.",
            enabled: !text.isEmpty && filled.count >= minAnswers,
            onAccept: {
                if let edited {
                    composer.poll(.edit(id: edited.id, question: text, answers: filled))
                } else {
                    let choices = several ? UInt32(filled.count) : 1
                    composer.poll(.create(question: text, answers: filled, maxChoices: choices, hiddenUntilEnd: hidden))
                }
                onClosed()
            },
            onClose: onClosed
        ) {
            Labeled("Question") { Field(text: $asked, "What do you want to ask?") }
            Labeled("Answers") {
                ForEach(answers.indices, id: \.self) { index in
                    HStack(spacing: 0) {
                        Field(text: Binding(get: { answers[safe: index] ?? "" }, set: { if index < answers.count { answers[index] = $0 } }), "Answer \(index + 1)")
                        if answers.count > minAnswers {
                            IconButton(Icons.close, "Remove answer \(index + 1)") { answers.remove(at: index) }
                        }
                    }
                }
            }
            if answers.count < maxAnswers {
                KithButton("Add answer", icon: Icons.add) { answers.append("") }
            }
            if edited == nil {
                SwitchRow("People can choose several answers", on: several) { several = $0 }
                SwitchRow("Hide the results until the poll ends", on: hidden) { hidden = $0 }
            }
        }
        .onAppear {
            guard !ready else { return }
            ready = true
            asked = edited?.poll.question ?? question
            answers = edited?.poll.answers.map(\.text) ?? Array(repeating: "", count: minAnswers)
        }
    }
}

extension Array {
    subscript(safe index: Int) -> Element? { indices.contains(index) ? self[index] : nil }
}
