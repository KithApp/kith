import KithCore
import SwiftUI

enum SettingsSection: CaseIterable {
    case profile, accounts, account, sessions, encryption, identity, blockLists
    case privacy, appearance, voice, notifications, emoji, gifs, advanced, about

    var group: String {
        switch self {
        case .profile, .accounts, .account, .sessions, .encryption, .identity, .blockLists: "You"
        default: "App"
        }
    }

    var label: String {
        switch self {
        case .profile: "Profile"
        case .accounts: "Accounts"
        case .account: "Login and contact"
        case .sessions: "Sessions"
        case .encryption: "Encryption"
        case .identity: "Being found"
        case .blockLists: "Block lists"
        case .privacy: "Privacy"
        case .appearance: "Appearance"
        case .voice: "Voice"
        case .notifications: "Notifications"
        case .emoji: "Emoji"
        case .gifs: "GIFs"
        case .advanced: "Advanced"
        case .about: "About"
        }
    }

    var icon: Icon {
        switch self {
        case .profile: Icons.account
        case .accounts: Icons.members
        case .account: Icons.email
        case .sessions: Icons.device
        case .encryption: Icons.shieldLock
        case .identity: Icons.search
        case .blockLists: Icons.ban
        case .privacy: Icons.eyeOff
        case .appearance: Icons.image
        case .voice: Icons.microphone
        case .notifications: Icons.bellOutline
        case .emoji: Icons.emoji
        case .gifs: Icons.star
        case .advanced: Icons.settings
        case .about: Icons.source
        }
    }
}

struct SettingsScreen: View {
    let state: AppState
    let onBack: () -> Void
    @State private var section: SettingsSection?
    @State private var last = SettingsSection.profile

    var body: some View {
        let shown = section ?? last
        Panes(open: section != nil, onClose: { section = nil }) {
            SectionList(state: state, onBack: onBack) { section = $0 }
        } empty: {
            SectionPage(state: state, section: shown, back: onBack)
        } above: {
            SectionPage(state: state, section: shown) { section = nil }
        }
        .onChange(of: section) { _, now in if let now { last = now } }
        .task {
            let client = state.client
            client.profile(command: .loadOwn)
            client.account(command: .load)
            client.security(command: .loadDevices)
            client.identity(command: .load)
            client.explore(command: .loadIgnored)
            client.loadStorageProtection()
        }
    }
}

private struct SectionPage: View {
    let state: AppState
    let section: SettingsSection
    let back: () -> Void

    var body: some View {
        switch section {
        case .profile: ProfilePage(state: state, back: back)
        case .accounts: AccountsPage(state: state, back: back)
        case .account: AccountPage(state: state, back: back)
        case .sessions: SessionsPage(state: state, back: back)
        case .encryption: EncryptionPage(state: state, back: back)
        case .identity: IdentityPage(state: state, back: back)
        case .blockLists: BlockListsPage(state: state, back: back)
        case .privacy: PrivacyPage(state: state, back: back)
        case .appearance: AppearancePage(state: state, back: back)
        case .voice: VoicePage(state: state, back: back)
        case .notifications: NotificationsPage(state: state, back: back)
        case .emoji: PacksPage(state: state, roomId: nil, onBack: back)
        case .gifs: GifsPage(state: state, back: back)
        case .advanced: AdvancedPage(state: state, back: back)
        case .about: AboutPage(state: state, back: back)
        }
    }
}

private struct SectionList: View {
    let state: AppState
    let onBack: () -> Void
    let onOpen: (SettingsSection) -> Void

    private var groups: [(String, [SettingsSection])] {
        var found: [(String, [SettingsSection])] = []
        for section in SettingsSection.allCases {
            if let last = found.indices.last, found[last].0 == section.group {
                found[last].1.append(section)
            } else {
                found.append((section.group, [section]))
            }
        }
        return found
    }

    var body: some View {
        VStack(spacing: 0) {
            Header("Settings", background: Palette.surface, back: onBack)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let own = state.rooms.view.own { ownRow(own) }
                    ForEach(groups, id: \.0) { group, sections in
                        SectionLabel(group)
                        ForEach(sections, id: \.self) { section in
                            MenuRow(section.icon, section.label, opens: true) { onOpen(section) }
                        }
                    }
                    MenuRow(Icons.logOut, "Sign out", danger: true) {
                        state.show(
                            .confirm(
                                title: "Sign out?",
                                accept: "Sign out",
                                hint: "Make sure you have your recovery key or another device, or you lose your encrypted messages.",
                                danger: true,
                                onAccept: { state.client.logout() }
                            )
                        )
                    }
                    .padding(.top, Sizes.gap)
                }
                .padding(Sizes.gap)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(Palette.surface.ignoresSafeArea())
    }

    private func ownRow(_ own: OwnPerson) -> some View {
        ListRow(
            own.name,
            detail: "\(own.userId)\n\(ownStatus(own))",
            onClick: { state.show(.status) },
            leading: {
            Avatar(
                own.userId,
                own.avatar,
                size: Sizes.avatarRail,
                presence: presenceColor(own.presence),
                around: Palette.surface
            )
            },
            trailing: { Glyph(Icons.edit, label: "Change your status") }
        )
    }
}
