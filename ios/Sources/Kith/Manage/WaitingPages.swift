import KithCore
import SwiftUI

struct WaitingPage: View {
    let state: AppState
    let model: ManageModel
    let back: () -> Void
    @State private var input = ""

    var body: some View {
        let query = input.trimmingCharacters(in: .whitespacesAndNewlines)
        let asking = (model.people[.knocking] ?? []).matching(state, query)
        let invited = (model.people[.invited] ?? []).matching(state, query)
        let roles = model.roles
        let mayDecline = roles.map { $0.ownLevel >= $0.kick } ?? false
        ListPane(
            "Invites",
            onBack: back,
            actions: { InviteButton(state: state, model: model) },
            top: { SearchField(input: $input) }
        ) {
            if asking.isEmpty && invited.isEmpty { Note("No pending invites.") }
            if !asking.isEmpty {
                SectionLabel("Asked to join")
                ForEach(asking, id: \.userId) { person in
                    WaitingRow(state: state, person: person, detail: person.reason ?? person.userId) {
                        if mayDecline { KithButton("Decline", kind: .quiet) { decline(person) } }
                        KithButton("Let in") {
                            state.client.server(command: .invite(roomId: model.id, userIds: [person.userId]))
                        }
                    }
                }
            }
            if !invited.isEmpty {
                SectionLabel("Invited")
                ForEach(invited, id: \.userId) { person in
                    let allowed = roles.map { mayDecline && person.powerLevel < $0.ownLevel } ?? false
                    WaitingRow(state: state, person: person, detail: person.userId) {
                        KithButton("Withdraw", enabled: allowed) { decline(person) }
                    }
                }
            }
        }
    }

    private func decline(_ person: ServerMember) {
        model.send(.moderate(roomId: model.id, userId: person.userId, moderation: .kick, reason: nil))
    }
}

struct BansPage: View {
    let state: AppState
    let model: ManageModel
    let back: () -> Void
    @State private var input = ""

    var body: some View {
        let query = input.trimmingCharacters(in: .whitespacesAndNewlines)
        let banned = (model.people[.banned] ?? []).matching(state, query)
        let allowed = model.roles.map { $0.ownLevel >= $0.ban } ?? false
        ListPane(
            "Banned people",
            detail: "They can't join until you unban them.",
            onBack: back,
            top: { SearchField(input: $input) }
        ) {
            if banned.isEmpty { Note("No one is banned.") }
            ForEach(banned, id: \.userId) { person in
                WaitingRow(state: state, person: person, detail: person.reason ?? "No reason given") {
                    KithButton("Unban", enabled: allowed) {
                        model.send(.moderate(roomId: model.id, userId: person.userId, moderation: .unban, reason: nil))
                    }
                }
            }
        }
    }
}
