import SwiftUI
import UserNotifications

struct AskToNotify: View {
    let state: AppState
    @State private var undecided = false

    var body: some View {
        let view = state.rooms.view
        let free = state.overlay == nil && state.auth == nil
        let ready = free && !view.loading && view.own != nil
        ZStack {
            Color.clear.frame(width: 0, height: 0)
            if undecided, !state.preferences.askedToNotify, ready {
                Prompt(
                    "Turn on notifications?",
                    accept: "Continue",
                    hint: "Kith uses them to tell you about new messages and calls.",
                    cancel: "Not now",
                    onAccept: {
                        state.preferences.notifyAsked()
                        Task {
                            _ = try? await UNUserNotificationCenter.current()
                                .requestAuthorization(options: [.alert, .sound, .badge])
                        }
                    },
                    onClose: { state.preferences.notifyAsked() }
                )
            }
        }
        .task {
            let settings = await UNUserNotificationCenter.current().notificationSettings()
            undecided = settings.authorizationStatus == .notDetermined
        }
    }
}
