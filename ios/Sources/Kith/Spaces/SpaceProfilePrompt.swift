import KithCore
import SwiftUI

struct SpaceProfilePrompt: View {
    let state: AppState
    let id: String
    let name: String
    let onClosed: () -> Void
    @State private var nickname = ""
    @State private var picture = AvatarChange.keep
    @State private var picking = false

    var body: some View {
        Prompt(
            "Space profile for \(name)",
            accept: "Save",
            hint: "Your nickname and picture in this space and all of its rooms you have joined. Leave the nickname empty to use your global name. Changing your global name later replaces it.",
            onAccept: {
                let typed = nickname.trimmingCharacters(in: .whitespacesAndNewlines)
                state.client.profile(
                    command: .setServerProfile(spaceId: id, name: typed.isEmpty ? nil : typed, avatar: picture)
                )
                onClosed()
            },
            onClose: onClosed
        ) {
            Field(text: $nickname, "Nickname")
            ViewThatFits(in: .horizontal) {
                HStack(spacing: Sizes.gap) { buttons }
                VStack(alignment: .leading, spacing: Sizes.gap) { buttons }
            }
            .picturePicker($picking, toasts: state.toasts) { picture = .set(value: $0) }
            Note(note)
        }
    }

    @ViewBuilder private var buttons: some View {
        KithButton("Change picture") { picking = true }
        KithButton("Use global picture") { picture = .remove }
    }

    private var note: String {
        switch picture {
        case .keep: "Keeps your current picture in this space."
        case .remove: "Uses your global picture."
        case .set: "Uses the new picture."
        }
    }
}
