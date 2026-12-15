import KithCore
import SwiftUI

private let topicLines = 1...6
private let histories: [(history: History, title: String)] = [
    (.anyone, "Anyone"),
    (.members, "Members"),
    (.sinceInvited, "Since invited"),
    (.sinceJoined, "Since joined"),
]

struct OverviewPage: View {
    let state: AppState
    let model: ManageModel
    let back: () -> Void

    var body: some View {
        SettingsPage(
            "Overview",
            hint: "The name, topic and image of this \(model.space ? "space" : "room"), and who can join it.",
            onBack: back
        ) {
            if let settings = model.settings {
                Repairs(state: state, model: model, settings: settings)
                Overview(state: state, model: model, settings: settings).id(settings)
            } else {
                Note("Loading the settings.")
            }
        }
    }
}

private struct Overview: View {
    let state: AppState
    let model: ManageModel
    let settings: RoomSettings
    @State private var name: String
    @State private var topic: String
    @State private var draft: SettingsDraft
    @State private var picking = false

    init(state: AppState, model: ManageModel, settings: RoomSettings) {
        self.state = state
        self.model = model
        self.settings = settings
        _name = State(initialValue: settings.name)
        _topic = State(initialValue: settings.topic)
        _draft = State(initialValue: SettingsDraft(settings))
    }

    var body: some View {
        let editable = settings.canEdit
        let changed = draft != SettingsDraft(settings) || name != settings.name || topic != settings.topic
        if !editable { Note("You need a higher role to change this.") }
        if changed && editable { SaveRow(onSave: save, onReset: reset) }
        SettingsGroup("Image") { picture(editable) }
        SettingsGroup(settings.isSpace ? "Space name" : "Room name") {
            Field(text: $name, "Name", enabled: editable)
        }
        SettingsGroup("Topic") {
            Field(text: $topic, "What is it about?", lines: topicLines, enabled: editable)
        }
        SettingsGroup("Who can join") {
            ForEach(accesses, id: \.title) { choice in
                RadioRow(
                    choice.title,
                    selected: draft.access == choice.access || choice.access == .serverMembers && draft.bySpace,
                    detail: choice.detail,
                    enabled: editable
                ) { draft.access = choice.access }
            }
            if draft.bySpace { AllowedSpaces(state: state, model: model, draft: $draft, editable: editable) }
        }
        SettingsGroup("Who can read old messages") {
            ForEach(histories, id: \.title) { choice in
                RadioRow(choice.title, selected: draft.history == choice.history, enabled: editable) {
                    draft.history = choice.history
                }
            }
        }
        SettingsGroup("More") {
            SwitchRow("Guests can join without an account", on: draft.guests, enabled: editable) {
                draft.guests = $0
            }
            if !settings.isSpace {
                SwitchRow(
                    "End-to-end encryption",
                    on: draft.encrypted,
                    detail: "It can't be turned off once it is on.",
                    enabled: editable && !settings.encrypted
                ) { draft.encrypted = $0 }
            }
            Version(state: state, model: model, settings: settings)
        }
        if changed && editable { SaveRow(onSave: save, onReset: reset) }
    }

    @ViewBuilder private func picture(_ editable: Bool) -> some View {
        let keep = draft.picture == .keep
        HStack(spacing: Sizes.gap) {
            Avatar(model.id, keep ? settings.avatar : nil, size: Sizes.avatarCard)
            if editable {
                KithButton("Upload image") { picking = true }
                if settings.avatar != nil && keep {
                    KithButton("Remove", kind: .quiet) { draft.picture = .remove }
                }
            }
        }
        .padding(.horizontal, Sizes.fieldPadding)
        .picturePicker($picking, toasts: state.toasts) { draft.picture = .set(value: $0) }
        if case .set = draft.picture { Note("The new image shows after you save.") }
    }

    private func save() {
        model.send(.saveSettings(
            roomId: model.id,
            update: SettingsUpdate(
                name: name.trimmingCharacters(in: .whitespacesAndNewlines),
                topic: topic.trimmingCharacters(in: .whitespacesAndNewlines),
                avatar: draft.picture,
                access: draft.access,
                allowedSpaces: draft.allowed,
                encrypted: draft.encrypted,
                history: draft.history,
                guests: draft.guests == settings.guests ? nil : draft.guests
            )
        ))
    }

    private func reset() {
        draft = SettingsDraft(settings)
        name = settings.name
        topic = settings.topic
    }
}

private struct SaveRow: View {
    let onSave: () -> Void
    let onReset: () -> Void

    var body: some View {
        HStack(spacing: Sizes.gap) {
            Note("You have unsaved changes").frame(maxWidth: .infinity, alignment: .leading)
            KithButton("Reset", kind: .quiet, onClick: onReset)
            KithButton("Save", kind: .primary, onClick: onSave)
        }
        .padding(.vertical, Sizes.gap)
    }
}
