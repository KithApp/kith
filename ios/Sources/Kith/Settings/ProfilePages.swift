import KithCore
import SwiftUI

private let presences: [(Presence, String)] = [
    (.online, "Online"),
    (.idle, "Idle"),
    (.doNotDisturb, "Do not disturb"),
    (.offline, "Invisible"),
]

struct ProfilePage: View {
    let state: AppState
    let back: () -> Void

    var body: some View {
        SettingsPage(
            "Profile",
            hint: "How other people see you. Your name and picture are public on your homeserver.",
            onBack: back
        ) {
            if let own = state.people.own {
                ProfileForm(state: state, own: own, support: state.people.support)
            } else {
                Note("Loading your profile.")
            }
        }
    }
}

private struct ProfileForm: View {
    let state: AppState
    let own: OwnProfile
    let support: ProfileSupport?
    @State private var name: String
    @State private var pronouns: String
    @State private var zone: String
    @State private var picking = false

    init(state: AppState, own: OwnProfile, support: ProfileSupport?) {
        self.state = state
        self.own = own
        self.support = support
        _name = State(initialValue: own.name ?? "")
        _pronouns = State(initialValue: own.pronouns ?? "")
        _zone = State(initialValue: own.timeZone ?? TimeZone.current.identifier)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) { parts }
            .onChange(of: own.name) { _, now in name = now ?? "" }
    }

    @ViewBuilder private var parts: some View {
        if support?.avatar != false {
            SettingsGroup("Picture") {
                HStack(spacing: Sizes.fieldPadding) {
                    Avatar(own.userId, own.avatar, size: Sizes.avatarCard)
                    KithButton("Change") { picking = true }
                    if own.avatar != nil {
                        KithButton("Remove") { send(.setAvatar(value: .remove)) }
                    }
                }
                .padding(Sizes.fieldPadding)
            }
            .picturePicker($picking, toasts: state.toasts) { send(.setAvatar(value: .set(value: $0))) }
        }
        if support?.displayName != false {
            SavedField(title: "Display name", hint: "Shown everywhere unless you set a space profile.") {
                Field(text: $name, "Display name")
                KithButton("Save") { send(.setName(value: name.trimmed)) }
            }
        }
        if support?.pronouns == true {
            SavedField(title: "Pronouns", hint: "Leave empty to hide them.") {
                Field(text: $pronouns, "they/them", keyboard: .name)
                KithButton("Save") {
                    send(.setPronouns(value: pronouns.trimmed.isEmpty ? nil : pronouns.trimmed))
                }
            }
        }
        if support?.timeZone == true {
            SavedField(title: "Time zone", hint: "Others see your local time on your profile.") {
                Field(text: $zone, "Europe/Rome", keyboard: .url)
                KithButton("Save") {
                    if TimeZone(identifier: zone.trimmed) != nil {
                        send(.setTimeZone(value: zone.trimmed))
                    } else {
                        state.toasts.error("That time zone isn't known. Use a name like Europe/Rome.")
                    }
                }
            }
            if own.timeZone != nil {
                KithButton("Hide the time zone") { send(.setTimeZone(value: nil)) }
            }
        }
    }

    private func send(_ command: ProfileCommand) { state.client.profile(command: command) }
}

private struct SavedField<Content: View>: View {
    let title: String
    let hint: String
    @ViewBuilder let content: () -> Content

    var body: some View {
        SettingsGroup(title) {
            Note(hint)
            HStack(spacing: Sizes.gap, content: content).padding(.horizontal, Sizes.fieldPadding)
        }
    }
}

struct StatusPrompt: View {
    let state: AppState
    let onClosed: () -> Void

    var body: some View {
        if let own = state.rooms.view.own {
            StatusForm(state: state, own: own, onClosed: onClosed)
        }
    }
}

private struct StatusForm: View {
    let state: AppState
    let own: OwnPerson
    let onClosed: () -> Void
    @State private var status: String
    @State private var presence: Presence

    init(state: AppState, own: OwnPerson, onClosed: @escaping () -> Void) {
        self.state = state
        self.own = own
        self.onClosed = onClosed
        _status = State(initialValue: own.status ?? "")
        _presence = State(initialValue: own.presence)
    }

    var body: some View {
        Prompt(
            "Your status",
            accept: "Save",
            hint: "Invisible looks offline to everyone else.",
            onAccept: {
                let text = status.trimmed
                state.client.profile(
                    command: .setPresence(presence: presence, status: text.isEmpty ? nil : text)
                )
                onClosed()
            },
            onClose: onClosed
        ) {
            Field(text: $status, "What are you up to?")
            ForEach(presences, id: \.1) { choice, label in
                RadioRow(label, selected: presence == choice) { presence = choice }
            }
            if own.status != nil {
                KithButton("Clear the message", kind: .quiet) {
                    state.client.profile(command: .setPresence(presence: presence, status: nil))
                    onClosed()
                }
            }
        }
    }
}
