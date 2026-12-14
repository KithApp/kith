package dev.alessiodam.kith.settings

import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.SecurityCommand
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.SecretField
import dev.alessiodam.kith.ui.Text

@Composable
fun UnlockPrompt(state: AppState, onClose: () -> Unit) {
    val key = rememberTextFieldState()
    val model = state.settings
    val unlock = {
        if (key.text.isNotEmpty() && !model.unlocking) {
            model.unlocking = true
            model.unlockProblem = null
            state.client.recover(key.trimmed())
        }
    }
    Prompt(
        "Unlock encrypted messages",
        if (model.unlocking) "Unlocking" else "Unlock",
        unlock,
        onClose,
        hint = "Enter the recovery key you saved when you set up encryption.",
        error = model.unlockProblem,
        enabled = !model.unlocking,
    ) {
        SecretField(key, "Recovery key", onDone = unlock)
        Text(
            "Lost your key? You can also confirm this device from another device where you are signed in.",
            style = LocalType.current.label,
        )
        Button("Verify with another device", {
            onClose()
            state.client.security(SecurityCommand.VerifyOwnDevice(null))
        })
    }
}

@Composable
fun RecoveryKeyPrompt(state: AppState, key: String) {
    val close = { state.settings.recoveryKey = null }
    Prompt(
        "Save your recovery key",
        "Done",
        close,
        close,
        hint = "You need this key to read encrypted messages on a new device. Keep it somewhere safe.",
        cancel = null,
    ) {
        SelectionContainer {
            Text(key, style = LocalType.current.code, color = Palette.TextBright)
        }
        Button("Copy", { state.copy(key) }, icon = Icons.Copy)
    }
}
