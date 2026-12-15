import KithCore
import SwiftUI

struct SpaceProfileForm: View {
    let state: AppState
    let id: String
    let onDone: () -> Void
    @State private var nickname = ""
    @State private var picture = AvatarChange.keep

    var body: some View {
        SheetForm(
            "Save",
            hint: "Only for this space and its rooms. Changing your global name later replaces the nickname.",
            onAccept: save
        ) {
            HStack(spacing: Sizes.fieldPadding) {
                PictureTile(path: chosen, label: "Choose a picture", toasts: state.toasts) {
                    picture = .set(value: $0)
                }
                Field(text: $nickname, "Nickname, or empty for your global name", onDone: save)
            }
            SwitchRow(
                "Use global picture",
                on: picture == .remove,
                detail: chosen == nil && picture != .remove ? "Your picture here stays as it is." : nil
            ) { picture = $0 ? .remove : .keep }
        }
    }

    private var chosen: String? {
        if case .set(let path) = picture { path } else { nil }
    }

    private func save() {
        state.client.profile(
            command: .setServerProfile(
                spaceId: id,
                name: nickname.trimmed.isEmpty ? nil : nickname.trimmed,
                avatar: picture
            )
        )
        onDone()
    }
}
