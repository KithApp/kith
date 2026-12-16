import KithCore
import SwiftUI

struct CreateTarget {
    let spaceId: String
    let parent: String?
    let kind: ChannelKind
}

extension CreateTarget? {
    var title: String {
        switch self?.kind {
        case nil: "Create a space"
        case .category: "Create a category"
        case .room: "Create a room"
        }
    }
}

struct CreateSheet: View {
    let state: AppState
    let target: CreateTarget?
    let onClosed: () -> Void

    var body: some View {
        Sheet(title: target.title, onClosed: onClosed) { sheet in
            CreateForm(state: state, target: target) { sheet.close() }
        }
    }
}

struct CreateForm: View {
    let state: AppState
    let target: CreateTarget?
    let onDone: () -> Void
    @State private var name = ""
    @State private var topic = ""
    @State private var isPublic = false
    @State private var voice = false
    @State private var encrypted = false
    @State private var picture: String?

    var body: some View {
        let advanced = state.advanced
        SheetForm(
            "Create",
            hint: hint,
            enabled: ready,
            error: advanced?.problem,
            onAccept: create
        ) {
            switch target?.kind {
            case nil:
                HStack(spacing: Sizes.fieldPadding) {
                    PictureTile(
                        path: picture,
                        label: picture == nil ? "Choose a picture" : "Change the picture",
                        toasts: state.toasts
                    ) { picture = $0 }
                    Field(text: $name, "Space name", focused: true, onDone: create)
                }
                SwitchRow(
                    "Public",
                    on: isPublic,
                    detail: isPublic ? "Anyone can join." : "Only people you invite can join."
                ) { isPublic = $0 }
            case .category:
                Field(text: $name, "Category name", focused: true, onDone: create)
            case .room:
                Field(text: $name, "Room name", focused: true)
                Field(text: $topic, "What this room is about")
                SwitchRow("Voice room", on: voice, detail: "Always open, people drop in to talk.") { voice = $0 }
                SwitchRow("Encrypt messages", on: encrypted, detail: "Encryption can be turned on later, but never turned off.") {
                    encrypted = $0
                }
                if let advanced {
                    AdvancedFields(model: advanced)
                } else {
                    ListRow(
                        "Advanced",
                        detail: "Room version",
                        onClick: { state.client.room(command: .loadVersions) },
                        trailing: { Glyph(Icons.chevronDown, color: Palette.muted) }
                    )
                }
            }
        }
        .onAppear { state.advanced = nil }
        .onDisappear { state.advanced = nil }
    }

    private var ready: Bool { !name.trimmed.isEmpty && state.advanced?.problem == nil }

    private var hint: String? {
        switch target?.kind {
        case nil: "A space groups rooms together. It starts with a general room."
        case .category: "Categories group rooms in the sidebar."
        case .room: nil
        }
    }

    private func create() {
        guard ready else { return }
        state.client.server(command: command(name.trimmed, state.advanced))
        onDone()
    }

    private func command(_ typed: String, _ advanced: Advanced?) -> ServerCommand {
        guard let target else {
            return .createServer(name: typed, avatar: picture, public: isPublic)
        }
        return .createChannel(
            spaceId: target.spaceId,
            parent: target.parent,
            name: typed,
            topic: topic.trimmed,
            kind: target.kind,
            encrypted: encrypted,
            voice: voice,
            version: advanced?.version,
            creators: advanced?.users ?? []
        )
    }
}
