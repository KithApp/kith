import KithCore
import SwiftUI

let accesses: [(access: Access, title: String, detail: String)] = [
    (.inviteOnly, "Invite only", "People need an invite from an admin or moderator."),
    (.public, "Anyone with the link", "Anyone on any homeserver can join, no invite needed."),
    (.knock, "Ask to join", "Anyone can ask, and an admin or moderator lets them in."),
    (.serverMembers, "Members of another space", "People in a space you pick can join without an invite."),
]

struct SettingsDraft: Equatable {
    var access: Access
    var allowed: [String]
    var encrypted: Bool
    var history: History
    var guests: Bool
    var picture = AvatarChange.keep

    init(_ settings: RoomSettings) {
        access = settings.access
        allowed = settings.allowedSpaces
        encrypted = settings.encrypted
        history = settings.history
        guests = settings.guests
    }

    var bySpace: Bool { access == .serverMembers || access == .knockOrServerMembers }
}

struct AllowedSpaces: View {
    let state: AppState
    let model: ManageModel
    @Binding var draft: SettingsDraft
    let editable: Bool

    var body: some View {
        let spaces = state.rooms.spaces.filter { $0.id != model.id }
        if spaces.isEmpty {
            Note("You are in no other space yet.")
        } else {
            Note("Spaces whose members can join")
            ForEach(spaces, id: \.id) { space in
                CheckRow(space.name, checked: draft.allowed.contains(space.id), enabled: editable) { picked in
                    if picked {
                        draft.allowed.append(space.id)
                    } else {
                        draft.allowed.removeAll { $0 == space.id }
                    }
                }
            }
            SwitchRow(
                "Other people can ask to join",
                on: draft.access == .knockOrServerMembers,
                enabled: editable
            ) { asks in
                draft.access = asks ? .knockOrServerMembers : .serverMembers
            }
        }
    }
}
