import KithCore
import SwiftUI

private let presences: [(Presence, String)] = [
    (.online, "Online"),
    (.idle, "Idle"),
    (.doNotDisturb, "Do not disturb"),
    (.offline, "Invisible"),
]

private func meaning(_ presence: Presence) -> String? {
    switch presence {
    case .online: nil
    case .idle: "After 10 min"
    case .doNotDisturb: "Mutes alerts"
    case .offline: "Appear offline"
    }
}

private let pictureSize: CGFloat = 88
private let badgeIcon: CGFloat = 16
private let dotSize: CGFloat = 10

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
    @State private var status: String
    @State private var zone: String
    @State private var showsTime: Bool
    @State private var picking = false
    @State private var pickingBanner = false

    init(state: AppState, own: OwnProfile, support: ProfileSupport?) {
        self.state = state
        self.own = own
        self.support = support
        _name = State(initialValue: own.name ?? "")
        _pronouns = State(initialValue: own.pronouns ?? "")
        _status = State(initialValue: own.status ?? "")
        _zone = State(initialValue: own.timeZone ?? TimeZone.current.identifier)
        _showsTime = State(initialValue: own.timeZone != nil)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Sizes.padding) {
            identity
            if support?.banner == true {
                Separator()
                banner
            }
            if support?.presence == true {
                Separator()
                presence
            }
            if support?.timeZone == true {
                Separator()
                time
            }
            if !changes.isEmpty {
                Separator()
                footer
            }
        }
        .padding(Sizes.padding)
        .background(Palette.surface, in: Shapes.panel)
        .onChange(of: own.name) { old, now in if name.trimmed == old ?? "" { name = now ?? "" } }
        .onChange(of: own.pronouns) { old, now in if pronouns.trimmed == old ?? "" { pronouns = now ?? "" } }
        .onChange(of: own.status) { old, now in if status.trimmed == old ?? "" { status = now ?? "" } }
        .onChange(of: own.timeZone) { old, now in
            guard showsTime == (old != nil), old == nil || zone.trimmed == old else { return }
            showsTime = now != nil
            if let now { zone = now }
        }
        .picturePicker($picking, toasts: state.toasts) { send(.setAvatar(value: .set(value: $0))) }
    }

    private var identity: some View {
        HStack(alignment: .top, spacing: Sizes.padding) {
            VStack(spacing: 0) {
                let picture = Avatar(own.userId, own.avatar, size: pictureSize, around: Palette.surface)
                if support?.avatar == false {
                    picture
                } else {
                    Button { picking = true } label: {
                        picture.overlay(alignment: .bottomTrailing) {
                            Glyph(Icons.edit, size: badgeIcon, color: Palette.text)
                                .padding(Sizes.gap / 2)
                                .background(Palette.selected, in: Shapes.small)
                                .padding(Sizes.gap / 2)
                        }
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel("Change picture")
                    if own.avatar != nil {
                        TextLink("Remove") { send(.setAvatar(value: .remove)) }
                    }
                }
            }
            VStack(alignment: .leading, spacing: Sizes.gap) {
                if support?.displayName == false {
                    KithText(own.name ?? own.userId, style: .title)
                } else {
                    Field(text: $name, "Display name")
                }
                if support?.pronouns == true { Field(text: $pronouns, "Pronouns, like they/them") }
                KithText(own.userId, style: .label, color: Palette.muted).textSelection(.enabled)
            }
        }
    }

    private var banner: some View {
        VStack(alignment: .leading, spacing: Sizes.gap) {
            ListRow("Banner", detail: "A wide picture at the top of your profile.", trailing: {
                if own.banner != nil {
                    KithButton("Remove", kind: .quiet) { send(.setBanner(value: nil)) }
                }
                KithButton(own.banner == nil ? "Add" : "Change") { pickingBanner = true }
            })
            if let banner = own.banner { Banner(media: banner) }
        }
        .picturePicker($pickingBanner, toasts: state.toasts) { send(.setBanner(value: $0)) }
    }

    private var presence: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(presences, id: \.1) { choice, label in
                ListRow(
                    label,
                    detail: choice == .offline && own.presence == .offline ? "You look offline to everyone else." : nil,
                    selected: own.presence == choice,
                    onClick: { send(.setPresence(presence: choice, status: own.status)) },
                    leading: {
                        Circle().fill(presenceColor(choice) ?? Palette.dim).frame(width: dotSize, height: dotSize)
                    }
                )
                .accessibilityAddTraits(own.presence == choice ? .isSelected : [])
            }
            Field(text: $status, "What are you up to?").padding(.top, Sizes.gap)
        }
    }

    private var time: some View {
        VStack(alignment: .leading, spacing: Sizes.gap) {
            SwitchRow("Show my local time", on: showsTime, detail: "People see what time it is for you.") {
                showsTime = $0
            }
            if showsTime { Field(text: $zone, "Europe/Rome", keyboard: .url) }
        }
    }

    private var footer: some View {
        HStack(spacing: Sizes.gap) {
            KithButton("Reset", kind: .quiet, onClick: reset)
            KithButton("Save", kind: .primary, wide: true, onClick: save)
        }
    }

    private var changes: [ProfileCommand] {
        func given(_ text: String) -> String? { text.trimmed.isEmpty ? nil : text.trimmed }
        var found: [ProfileCommand] = []
        if name.trimmed != own.name ?? "" { found.append(.setName(value: name.trimmed)) }
        if given(pronouns) != own.pronouns { found.append(.setPronouns(value: given(pronouns))) }
        let shown = showsTime ? given(zone) : nil
        if shown != own.timeZone { found.append(.setTimeZone(value: shown)) }
        if given(status) != own.status {
            found.append(.setPresence(presence: own.presence, status: given(status)))
        }
        return found
    }

    private func save() {
        if showsTime, TimeZone(identifier: zone.trimmed) == nil {
            state.toasts.error("That time zone isn't known. Use a name like Europe/Rome.")
            return
        }
        UIApplication.shared.hideKeyboard()
        changes.forEach(send)
    }

    private func reset() {
        name = own.name ?? ""
        pronouns = own.pronouns ?? ""
        status = own.status ?? ""
        zone = own.timeZone ?? TimeZone.current.identifier
        showsTime = own.timeZone != nil
    }

    private func send(_ command: ProfileCommand) { state.client.profile(command: command) }
}

struct StatusSheet: View {
    let state: AppState
    let onClosed: () -> Void

    var body: some View {
        if let own = state.rooms.view.own {
            Sheet(title: own.name, onClosed: onClosed) { sheet in
                MenuRow(Icons.accountEdit, "Edit profile", opens: true) {
                    sheet.close { state.openSettings(.profile) }
                }
                StatusForm(state: state, own: own) { sheet.close() }
                MenuDivider()
                let others = state.settings.accounts.filter { $0.id != state.settings.active }
                if !others.isEmpty { SectionLabel("Switch account") }
                ForEach(others, id: \.id) { account in
                    ListRow(account.name ?? account.userId, detail: account.userId, onClick: {
                        sheet.close { state.switchAccount(account.id) }
                    }, leading: {
                        Avatar(account.userId, account.avatar, size: Sizes.avatarList)
                    })
                }
                MenuRow(Icons.add, "Add account") { sheet.close { state.addAccount() } }
            }
        }
    }
}

private struct StatusForm: View {
    let state: AppState
    let own: OwnPerson
    let onDone: () -> Void
    @State private var status: String
    @State private var presence: Presence

    init(state: AppState, own: OwnPerson, onDone: @escaping () -> Void) {
        self.state = state
        self.own = own
        self.onDone = onDone
        _status = State(initialValue: own.status ?? "")
        _presence = State(initialValue: own.presence)
    }

    var body: some View {
        SheetForm(
            "Save",
            onAccept: {
                let text = status.trimmed
                state.client.profile(
                    command: .setPresence(presence: presence, status: text.isEmpty ? nil : text)
                )
                onDone()
            }
        ) {
            Field(text: $status, "Set a status", trailing: {
                if !status.isEmpty {
                    IconButton(Icons.close, "Clear") { status = "" }
                }
            })
            ForEach(presences, id: \.1) { choice, label in
                RadioRow(label, selected: presence == choice, detail: meaning(choice)) { presence = choice }
            }
        }
    }
}
