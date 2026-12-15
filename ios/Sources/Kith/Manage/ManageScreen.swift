import KithCore
import SwiftUI

enum Part: CaseIterable {
    case overview, roles, members, rooms, emoji, invites, bans, addresses, homeservers

    var label: String {
        switch self {
        case .overview: "Overview"
        case .roles: "Roles"
        case .members: "Members"
        case .rooms: "Rooms"
        case .emoji: "Emoji"
        case .invites: "Invites"
        case .bans: "Banned people"
        case .addresses: "Addresses"
        case .homeservers: "Homeservers"
        }
    }

    var icon: Icon {
        switch self {
        case .overview: Icons.edit
        case .roles: Icons.shieldLock
        case .members: Icons.members
        case .rooms: Icons.channel
        case .emoji: Icons.emoji
        case .invites: Icons.accountPlus
        case .bans: Icons.ban
        case .addresses: Icons.link
        case .homeservers: Icons.compass
        }
    }

    var access: Bool {
        switch self {
        case .invites, .bans, .addresses, .homeservers: true
        default: false
        }
    }
}

struct ManageScreen: View {
    let state: AppState
    let model: ManageModel
    let onBack: () -> Void
    @State private var last = Part.overview

    var body: some View {
        let shown = model.part ?? last
        Panes(open: model.part != nil, onClose: { model.part = nil }) {
            PartList(state: state, model: model, onBack: onBack) { model.part = $0 }
        } empty: {
            PartPage(state: state, model: model, part: shown, back: onBack)
        } above: {
            PartPage(state: state, model: model, part: shown) { model.part = nil }
        }
        .onChange(of: model.part, initial: true) { _, part in if let part { last = part } }
        .task(id: ObjectIdentifier(model)) { model.load() }
    }
}

private struct PartPage: View {
    let state: AppState
    let model: ManageModel
    let part: Part
    let back: () -> Void

    var body: some View {
        switch part {
        case .overview: OverviewPage(state: state, model: model, back: back)
        case .roles: RolesPage(state: state, model: model, back: back)
        case .members: MembersPage(state: state, model: model, back: back)
        case .rooms: RoomsPage(state: state, model: model, back: back)
        case .emoji: PacksPage(state: state, roomId: model.id, onBack: back)
        case .invites: WaitingPage(state: state, model: model, back: back)
        case .bans: BansPage(state: state, model: model, back: back)
        case .addresses: AddressesPage(state: state, model: model, back: back)
        case .homeservers: HomeserversPage(state: state, model: model, back: back)
        }
    }
}

private struct PartList: View {
    let state: AppState
    let model: ManageModel
    let onBack: () -> Void
    let onOpen: (Part) -> Void

    var body: some View {
        let given = model.settings?.name ?? ""
        let name = given.isEmpty ? state.placeName(model.id) : given
        let shown = Part.allCases.filter { $0 != .rooms || model.space }
        ListPane(name, detail: model.space ? "Space settings" : "Room settings", onBack: onBack) {
            SectionLabel(model.space ? "Space" : "Room")
            ForEach(shown.filter { !$0.access }, id: \.self) { row($0) }
            SectionLabel("Access")
            ForEach(shown.filter(\.access), id: \.self) { row($0) }
            Separator()
            MenuRow(Icons.logOut, model.space ? "Leave space" : "Leave room", danger: true) {
                if model.space {
                    state.show(.leaveSpace(id: model.id, name: name))
                } else {
                    state.show(.leave(id: model.id, name: name, direct: false))
                }
            }
        }
    }

    private func row(_ part: Part) -> some View {
        let waiting = model.people[.knocking]?.count ?? 0
        return MenuRow(
            part.icon,
            part.label,
            detail: part == .invites && waiting > 0 ? "\(waiting) asked to join" : nil,
            opens: true
        ) { onOpen(part) }
    }
}
