import KithCore
import SwiftUI

struct UnlockPrompt: View {
    let state: AppState
    let onClosed: () -> Void
    @State private var key = ""

    var body: some View {
        let model = state.settings
        Prompt(
            "Unlock encrypted messages",
            accept: model.unlocking ? "Unlocking" : "Unlock",
            hint: "Enter the recovery key you saved when you set up encryption.",
            enabled: !model.unlocking,
            error: model.unlockProblem,
            onAccept: unlock,
            onClose: onClosed
        ) {
            SecretField(text: $key, "Recovery key", onDone: unlock)
            KithText(
                "Lost your key? You can also confirm this device from another device where you are signed in.",
                style: .label
            )
            KithButton("Verify with another device") {
                onClosed()
                state.client.security(command: .verifyOwnDevice(value: nil))
            }
        }
    }

    private func unlock() {
        let model = state.settings
        guard !key.isEmpty, !model.unlocking else { return }
        model.unlocking = true
        model.unlockProblem = nil
        state.client.recover(key: key.trimmed)
    }
}

struct RecoveryKeyPrompt: View {
    let state: AppState
    let key: String

    var body: some View {
        let close = { state.settings.recoveryKey = nil }
        Prompt(
            "Save your recovery key",
            accept: "Done",
            hint: "You need this key to read encrypted messages on a new device. Keep it somewhere safe.",
            cancel: nil,
            onAccept: close,
            onClose: close
        ) {
            KithText(key, style: .code, color: Palette.textBright).textSelection(.enabled)
            KithButton("Copy", icon: Icons.copy) { state.copy(key) }
        }
    }
}
