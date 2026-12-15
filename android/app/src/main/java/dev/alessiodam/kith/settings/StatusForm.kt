package dev.alessiodam.kith.settings

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.Presence
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.rooms.presenceColor
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.SheetForm

private val Presences = listOf(
    Presence.ONLINE to "Online",
    Presence.IDLE to "Idle",
    Presence.DO_NOT_DISTURB to "Do not disturb",
    Presence.OFFLINE to "Invisible",
)

@Composable
fun PresenceRows(chosen: Presence, onChoose: (Presence) -> Unit) = Column {
    Presences.forEach { (choice, label) ->
        RadioRow(
            label,
            chosen == choice,
            { onChoose(choice) },
            detail = "You look offline to everyone else.".takeIf { choice == Presence.OFFLINE },
            color = presenceColor(choice) ?: Palette.Dim,
        )
    }
}

@Composable
fun StatusForm(state: AppState, onClosed: () -> Unit) {
    val own = state.rooms.view.own ?: return
    val status = rememberTextFieldState(own.status.orEmpty())
    var presence by remember { mutableStateOf(own.presence) }
    SheetForm(
        "Your status",
        "Save",
        { sheet ->
            val command = ProfileCommand.SetPresence(presence, status.trimmed().ifEmpty { null })
            sheet.close { state.client.profile(command) }
        },
        onClosed,
    ) {
        Field(status, "What are you up to?") {
            if (status.text.isNotEmpty()) {
                IconButton(Icons.Close, "Clear the message", { status.clearText() })
            }
        }
        PresenceRows(presence) { presence = it }
    }
}
