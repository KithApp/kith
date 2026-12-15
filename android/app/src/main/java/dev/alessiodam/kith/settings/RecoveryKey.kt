package dev.alessiodam.kith.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.SecretField
import dev.alessiodam.kith.ui.Text

private const val KEEP =
    "You need this key to read encrypted messages on a new device. Keep it somewhere safe."
const val WORKING = "Working"

enum class KeyPlace { SetUp, Show, Backup, Change, Reset }

@Composable
fun KeyBlock(state: AppState, place: KeyPlace) {
    val model = state.settings
    val key = model.recoveryKey?.takeIf { model.keyPlace == place } ?: return
    Column(
        Modifier
            .padding(horizontal = Sizes.FieldPadding)
            .padding(bottom = Sizes.Gap),
        verticalArrangement = Arrangement.spacedBy(Sizes.Gap),
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .clip(Shapes.Small)
                .background(Palette.Field),
        ) {
            SelectionContainer {
                Text(
                    key,
                    Modifier.padding(Sizes.FieldPadding),
                    style = LocalType.current.code,
                    color = Palette.TextBright,
                )
            }
            Row {
                Button("Copy", { state.copy(key) }, kind = ButtonKind.Quiet, icon = Icons.Copy)
                Button("Hide", model::hideKey, kind = ButtonKind.Quiet, icon = Icons.EyeOff)
            }
        }
        Text(KEEP, style = LocalType.current.label, color = Palette.Muted)
    }
}

@Composable
fun UnlockKey(state: AppState) {
    ListRow(
        "Unlock with your recovery key",
        detail = "Enter the key you saved when you set up recovery. It is then kept on this phone so it unlocks by itself.",
    )
    KeyField(state, "Unlock", "Unlocking")
}

@Composable
fun AddKey(state: AppState) {
    var open by remember { mutableStateOf(false) }
    ActionRow(
        "Add your recovery key",
        "This phone doesn't have it yet. Kith needs it to sync your drafts. Another device shows it in the same place.",
        "Add",
        { open = true },
        primary = true,
        enabled = !open,
    )
    if (open) {
        KeyField(state, "Add", "Adding")
    }
}

@Composable
private fun KeyField(state: AppState, accept: String, working: String) {
    val key = rememberTextFieldState()
    val model = state.settings
    val unlock = {
        if (key.text.isNotEmpty() && !model.unlocking) {
            model.unlocking = true
            model.unlockProblem = null
            state.client.recover(key.trimmed())
        }
    }
    Column(
        Modifier
            .padding(horizontal = Sizes.FieldPadding)
            .padding(bottom = Sizes.Gap),
        verticalArrangement = Arrangement.spacedBy(Sizes.Gap),
    ) {
        SecretField(key, "Recovery key", onDone = unlock)
        model.unlockProblem?.let { Text(it, style = LocalType.current.label, color = Palette.Error) }
        Button(
            if (model.unlocking) working else accept,
            unlock,
            Modifier.fillMaxWidth(),
            kind = ButtonKind.Primary,
            enabled = key.text.isNotEmpty() && !model.unlocking,
        )
    }
}

@Composable
fun RecoveryKeyPrompt(state: AppState, key: String) {
    val close = state.settings::hideKey
    Prompt(
        "Save your recovery key",
        "Done",
        close,
        close,
        hint = KEEP,
        cancel = null,
    ) {
        SelectionContainer {
            Text(key, style = LocalType.current.code, color = Palette.TextBright)
        }
        Button("Copy", { state.copy(key) }, icon = Icons.Copy)
    }
}
