package dev.alessiodam.kith.spaces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.compose.rememberPicturePicker
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.PictureTile
import dev.alessiodam.kith.ui.SheetForm
import dev.alessiodam.kith.ui.SwitchRow

class CreateTarget(val spaceId: String, val parent: String?, val kind: ChannelKind)

@Composable
fun CreateForm(
    state: AppState,
    target: CreateTarget?,
    onCreate: (ServerCommand) -> Unit,
    onClosed: () -> Unit,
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
    val (title, hint) = when (target?.kind) {
        null -> "Create a space" to
            "A space groups rooms together. It starts with a general room."
        ChannelKind.CATEGORY -> "Create a category" to "A category groups rooms in the sidebar."
        ChannelKind.ROOM -> "Create a room" to null
    }
    SheetForm(
        title,
        "Create",
        { sheet ->
            val command = if (target == null) {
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
            }
            sheet.close { onCreate(command) }
        },
        onClosed,
        hint = hint,
        enabled = name.trimmed().isNotEmpty() && advanced?.problem == null,
        error = advanced?.problem,
    ) {
        when (target?.kind) {
            null -> {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    val label = if (picture == null) "Choose a picture" else "Change the picture"
                    PictureTile(picture, label, pick)
                    Field(name, "Space name", Modifier.weight(1f))
                }
                SwitchRow(
                    "Public",
                    public,
                    { public = it },
                    detail = if (public) "Anyone can join." else "Only people you invite can join.",
                )
            }
            ChannelKind.CATEGORY -> Field(name, "Category name")
            ChannelKind.ROOM -> {
                Field(name, "Room name")
                Field(topic, "Topic, if you want one")
                SwitchRow(
                    "Voice room",
                    voice,
                    { voice = it },
                    detail = "Always open, people drop in to talk.",
                )
                SwitchRow(
                    "Encrypt messages",
                    encrypted,
                    { encrypted = it },
                    detail = "Can't be turned off once it is on.",
                )
                if (advanced == null) {
                    ListRow(
                        "Advanced",
                        detail = "Room version",
                        onClick = { state.client.room(RoomCommand.LoadVersions) },
                    ) { Glyph(Icons.ChevronDown, color = Palette.Muted) }
                } else {
                    AdvancedFields(advanced)
                }
            }
        }
    }
}
