package dev.alessiodam.kith.manage

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.Access
import dev.alessiodam.kith.core.AvatarChange
import dev.alessiodam.kith.core.History
import dev.alessiodam.kith.core.RoomSettings
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.core.SettingsUpdate
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.settings.rememberPicturePicker
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.SwitchRow

private val Histories = listOf(
    History.ANYONE to "Anyone",
    History.MEMBERS to "Members",
    History.SINCE_INVITED to "Since invited",
    History.SINCE_JOINED to "Since joined",
)
@Composable
fun OverviewPage(state: AppState, model: ManageModel, back: () -> Unit) {
    val what = if (model.space) "space" else "room"
    SettingsPage(
        "Overview",
        "The name, topic and image of this $what, and who can join it.",
        back,
    ) {
        val settings = model.settings
        if (settings == null) {
            Note("Loading the settings.")
        } else {
            Repairs(state, model, settings)
            key(settings) { Overview(state, model, settings) }
        }
    }
}

@Composable
private fun Overview(state: AppState, model: ManageModel, settings: RoomSettings) {
    val name = rememberTextFieldState(settings.name)
    val topic = rememberTextFieldState(settings.topic)
    val before = remember { draftOf(settings) }
    var draft by remember { mutableStateOf(before) }
    val editable = settings.canEdit
    if (!editable) {
        Note("You need a higher role to change this.")
    }
    val changed = draft != before || name.text.toString() != settings.name ||
        topic.text.toString() != settings.topic
    val save = {
        model.send(ServerCommand.SaveSettings(
                model.id,
                SettingsUpdate(
                    name.text.toString().trim(),
                    topic.text.toString().trim(),
                    draft.picture,
                    draft.access,
                    draft.allowed,
                    draft.encrypted,
                    draft.history,
                    draft.guests.takeIf { it != settings.guests },
                ),
            ),
        )
    }
    val reset = {
        draft = before
        name.setTextAndPlaceCursorAtEnd(settings.name)
        topic.setTextAndPlaceCursorAtEnd(settings.topic)
    }
    if (changed && editable) {
        SaveRow(save, reset)
    }
    Group("Image") {
        Picture(state, model, settings, draft.picture, editable) { draft = draft.copy(picture = it) }
    }
    Group(if (settings.isSpace) "Space name" else "Room name") {
        Field(name, "Name", enabled = editable)
    }
    Group("Topic") {
        Field(
            topic,
            "What is it about?",
            lines = TextFieldLineLimits.MultiLine(1, 6),
            enabled = editable,
        )
    }
    Group("Who can join") {
        Accesses.forEach { (access, title, detail) ->
            val selected = draft.access == access ||
                access == Access.SERVER_MEMBERS && draft.bySpace
            RadioRow(title, selected, { draft = draft.copy(access = access) }, detail, editable)
        }
        if (draft.bySpace) {
            AllowedSpaces(state, model, draft, editable) { draft = it }
        }
    }
    Group("Who can read old messages") {
        Histories.forEach { (history, title) ->
            RadioRow(
                title,
                draft.history == history,
                { draft = draft.copy(history = history) },
                enabled = editable,
            )
        }
    }
    Group("More") {
        SwitchRow(
            "Guests can join without an account",
            draft.guests,
            { draft = draft.copy(guests = it) },
            enabled = editable,
        )
        if (!settings.isSpace) {
            SwitchRow(
                "End-to-end encryption",
                draft.encrypted,
                { draft = draft.copy(encrypted = it) },
                detail = "It can't be turned off once it is on.",
                enabled = editable && !settings.encrypted,
            )
        }
        Version(state, model, settings)
    }
    if (changed && editable) {
        SaveRow(save, reset)
    }
}

@Composable
private fun SaveRow(onSave: () -> Unit, onReset: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(vertical = Sizes.Gap),
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap, Alignment.End),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Note("You have unsaved changes", Modifier.weight(1f))
        Button("Reset", onReset, kind = ButtonKind.Quiet)
        Button("Save", onSave, kind = ButtonKind.Primary)
    }
}

@Composable
private fun Picture(
    state: AppState,
    model: ManageModel,
    settings: RoomSettings,
    change: AvatarChange,
    editable: Boolean,
    onChange: (AvatarChange) -> Unit,
) {
    val pick = rememberPicturePicker(state) { onChange(AvatarChange.Set(it)) }
    Row(
        Modifier.padding(horizontal = Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Avatar(
            model.id,
            settings.avatar.takeIf { change == AvatarChange.Keep },
            Sizes.AvatarCard,
        )
        if (editable) {
            Button("Upload image", pick)
            if (settings.avatar != null && change == AvatarChange.Keep) {
                Button("Remove", { onChange(AvatarChange.Remove) }, kind = ButtonKind.Quiet)
            }
        }
    }
    if (change is AvatarChange.Set) {
        Note("The new image shows after you save.")
    }
}
