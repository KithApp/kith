package dev.alessiodam.kith.settings

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts.PickVisualMedia
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.compose.copyForUpload
import dev.alessiodam.kith.core.AvatarChange
import dev.alessiodam.kith.core.Presence
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.RadioRow
import java.time.DateTimeException
import java.time.ZoneId
import kotlinx.coroutines.launch

private val Presences = listOf(
    Presence.ONLINE to "Online",
    Presence.IDLE to "Idle",
    Presence.DO_NOT_DISTURB to "Do not disturb",
    Presence.OFFLINE to "Invisible",
)

@Composable
fun rememberPicturePicker(state: AppState, onPicked: (String) -> Unit): () -> Unit {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val picker = rememberLauncherForActivityResult(PickVisualMedia()) { address ->
        if (address != null) {
            scope.launch {
                val path = copyForUpload(context, address)
                if (path == null) {
                    state.toasts.error("Couldn't read that picture.")
                } else {
                    onPicked(path)
                }
            }
        }
    }
    return { picker.launch(PickVisualMediaRequest(PickVisualMedia.ImageOnly)) }
}

@Composable
fun ProfilePage(state: AppState, back: () -> Unit) {
    val own = state.people.own
    val support = state.people.support
    val send = { command: ProfileCommand -> state.client.profile(command) }
    SettingsPage(
        "Profile",
        "How other people see you. Your name and picture are public on your homeserver.",
        back,
    ) {
        if (own == null) {
            Note("Loading your profile.")
            return@SettingsPage
        }
        val name = rememberTextFieldState(own.name.orEmpty())
        val pronouns = rememberTextFieldState(own.pronouns.orEmpty())
        val zone = rememberTextFieldState(own.timeZone ?: ZoneId.systemDefault().id)
        LaunchedEffect(own.name) { name.setTextAndPlaceCursorAtEnd(own.name.orEmpty()) }
        if (support?.avatar != false) {
            val pick = rememberPicturePicker(state) {
                send(ProfileCommand.SetAvatar(AvatarChange.Set(it)))
            }
            Group("Picture") {
                Row(
                    Modifier.padding(Sizes.FieldPadding),
                    horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Avatar(own.userId, own.avatar, Sizes.AvatarCard)
                    Button("Change", pick)
                    if (own.avatar != null) {
                        Button("Remove", { send(ProfileCommand.SetAvatar(AvatarChange.Remove)) })
                    }
                }
            }
        }
        if (support?.displayName != false) {
            Saved("Display name", "Shown everywhere unless you set a space profile.") {
                Field(name, "Display name", Modifier.weight(1f))
                Button("Save", { send(ProfileCommand.SetName(name.trimmed())) })
            }
        }
        if (support?.pronouns == true) {
            Saved("Pronouns", "Leave empty to hide them.") {
                Field(pronouns, "they/them", Modifier.weight(1f), keyboard = Keyboards.Name)
                Button("Save", {
                    send(ProfileCommand.SetPronouns(pronouns.trimmed().ifEmpty { null }))
                })
            }
        }
        if (support?.timeZone == true) {
            Saved("Time zone", "Others see your local time on your profile.") {
                Field(zone, "Europe/Rome", Modifier.weight(1f), keyboard = Keyboards.Url)
                Button("Save", {
                    if (known(zone.trimmed())) {
                        send(ProfileCommand.SetTimeZone(zone.trimmed()))
                    } else {
                        state.toasts.error(
                            "That time zone isn't known. Use a name like Europe/Rome.",
                        )
                    }
                })
            }
            if (own.timeZone != null) {
                Button("Hide the time zone", { send(ProfileCommand.SetTimeZone(null)) })
            }
        }
    }
}

private fun known(zone: String) = try {
    ZoneId.of(zone)
    true
} catch (_: DateTimeException) {
    false
}

@Composable
private fun Saved(
    title: String,
    hint: String,
    content: @Composable RowScope.() -> Unit,
) {
    Group(title) {
        Note(hint)
        Row(
            Modifier.padding(horizontal = Sizes.FieldPadding),
            horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
            content = content,
        )
    }
}

@Composable
fun StatusPrompt(state: AppState, onClose: () -> Unit) {
    val own = state.rooms.view.own ?: return
    val status = rememberTextFieldState(own.status.orEmpty())
    var presence by remember { mutableStateOf(own.presence) }
    Prompt(
        "Your status",
        "Save",
        {
            state.client.profile(
                ProfileCommand.SetPresence(presence, status.trimmed().ifEmpty { null }),
            )
            onClose()
        },
        onClose,
        hint = "Invisible looks offline to everyone else.",
    ) {
        Field(status, "What are you up to?")
        Presences.forEach { (choice, label) ->
            RadioRow(label, presence == choice, { presence = choice })
        }
        if (own.status != null) {
            Button("Clear the message", {
                state.client.profile(ProfileCommand.SetPresence(presence, null))
                onClose()
            }, kind = ButtonKind.Quiet)
        }
    }
}
