package dev.alessiodam.kith.spaces

import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.login.Labeled
import dev.alessiodam.kith.settings.rememberPicturePicker
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Choices
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.SwitchRow

class CreateTarget(val spaceId: String, val parent: String?, val kind: ChannelKind)

@Composable
fun CreatePrompt(
    state: AppState,
    target: CreateTarget?,
    onCreate: (ServerCommand) -> Unit,
    onClose: () -> Unit,
) {
    val name = rememberTextFieldState()
    val topic = rememberTextFieldState()
    var public by remember { mutableStateOf(false) }
    var voice by remember { mutableStateOf(false) }
    var encrypted by remember { mutableStateOf(false) }
    var picture by remember { mutableStateOf<String?>(null) }
    val pick = rememberPicturePicker(state) { picture = it }
    val advanced = state.advanced
    DisposableEffect(Unit) { onDispose { state.advanced = null } }
    val room = target?.kind == ChannelKind.ROOM
    val (title, hint) = when (target?.kind) {
        null -> "Create a space" to
            "A space groups rooms together. It starts with a general room."
        ChannelKind.CATEGORY -> "Create a category" to "Categories group rooms in the sidebar."
        ChannelKind.ROOM -> "Create a room" to
            "Encryption can be turned on later, but never turned off."
    }
    Prompt(
        title,
        "Create",
        {
            onCreate(
                if (target == null) {
                    ServerCommand.CreateServer(name.trimmed(), picture, public)
                } else {
                    ServerCommand.CreateChannel(
                        target.spaceId,
                        target.parent,
                        name.trimmed(),
                        topic.trimmed(),
                        target.kind,
                        encrypted,
                        voice,
                        advanced?.version,
                        advanced?.users.orEmpty(),
                    )
                },
            )
            onClose()
        },
        onClose,
        hint = hint,
        enabled = name.trimmed().isNotEmpty() && advanced?.problem == null,
        error = advanced?.problem,
    ) {
        Labeled("Name") { Field(name, "Name") }
        if (target == null) {
            Labeled("Who can join") {
                Choices(listOf("Invite only", "Public"), if (public) 1 else 0) { public = it == 1 }
            }
            Button(if (picture == null) "Choose picture" else "Picture chosen", pick)
        }
        if (room) {
            Labeled("Topic") { Field(topic, "What this room is about") }
            SwitchRow("Voice room", voice, { voice = it })
            SwitchRow("Encrypt messages", encrypted, { encrypted = it })
            if (advanced == null) {
                Button(
                    "Advanced",
                    { state.client.room(RoomCommand.LoadVersions) },
                    kind = ButtonKind.Quiet,
                )
            } else {
                AdvancedFields(advanced)
            }
        }
    }
}
