import KithCore
import SwiftUI

struct CreateTarget {
    let spaceId: String
    let parent: String?
    let kind: ChannelKind
}

struct CreatePrompt: View {
    let state: AppState
    let target: CreateTarget?
    let onClosed: () -> Void
    @State private var name = ""
    @State private var topic = ""
    @State private var isPublic = false
    @State private var voice = false
    @State private var encrypted = false
    @State private var picture: String?
    @State private var picking = false

    var body: some View {
        let advanced = state.advanced
        let typed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        Prompt(
            texts.title,
            accept: "Create",
            hint: texts.hint,
            enabled: !typed.isEmpty && advanced?.problem == nil,
            error: advanced?.problem,
            onAccept: {
                state.client.server(command: command(typed, advanced))
                onClosed()
            },
            onClose: onClosed
        ) {
            Labeled("Name") { Field(text: $name, "Name") }
            if target == nil {
                Labeled("Who can join") {
                    ChoiceBar(labels: ["Invite only", "Public"], selected: isPublic ? 1 : 0) { isPublic = $0 == 1 }
                }
                KithButton(picture == nil ? "Choose picture" : "Picture chosen") { picking = true }
                    .picturePicker($picking, toasts: state.toasts) { picture = $0 }
            }
            if target?.kind == .room {
                Labeled("Topic") { Field(text: $topic, "What this room is about") }
                SwitchRow("Voice room", on: voice) { voice = $0 }
                SwitchRow("Encrypt messages", on: encrypted) { encrypted = $0 }
                if let advanced {
                    AdvancedFields(model: advanced)
                } else {
                    KithButton("Advanced", kind: .quiet) { state.client.room(command: .loadVersions) }
                }
            }
        }
        .onDisappear { state.advanced = nil }
    }

    private var texts: (title: String, hint: String) {
        switch target?.kind {
        case nil: ("Create a space", "A space groups rooms together. It starts with a general room.")
        case .category: ("Create a category", "Categories group rooms in the sidebar.")
        case .room: ("Create a room", "Encryption can be turned on later, but never turned off.")
        }
    }

    private func command(_ typed: String, _ advanced: Advanced?) -> ServerCommand {
        guard let target else {
            return .createServer(name: typed, avatar: picture, public: isPublic)
        }
        return .createChannel(
            spaceId: target.spaceId,
            parent: target.parent,
            name: typed,
            topic: topic.trimmingCharacters(in: .whitespacesAndNewlines),
            kind: target.kind,
            encrypted: encrypted,
            voice: voice,
            version: advanced?.version,
            creators: advanced?.users ?? []
        )
    }
}
