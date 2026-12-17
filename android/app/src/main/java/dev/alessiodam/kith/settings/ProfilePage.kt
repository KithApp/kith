package dev.alessiodam.kith.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.compose.rememberPicturePicker
import dev.alessiodam.kith.core.AvatarChange
import dev.alessiodam.kith.core.OwnProfile
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.members.Banner
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Separator
import dev.alessiodam.kith.ui.SwitchRow
import dev.alessiodam.kith.ui.Text
import dev.alessiodam.kith.ui.avatarShape

private val PortraitSize = 88.dp

@Composable
fun ProfilePage(state: AppState, back: () -> Unit) {
    val own = state.people.own
    val support = state.people.support
    val editor = state.people.editor
    val client = state.client
    val changes = editor.changes()
    SettingsPage("Profile", "How other people see you. Your name and picture are public on your homeserver.", back, bottom = {
        if (changes.isNotEmpty()) {
            SaveBar(editor::reset) { if (editor.check()) changes.forEach(client::profile) }
        }
    }) {
        if (own == null) {
            Note("Loading your profile.")
            return@SettingsPage
        }
        Column(
            Modifier.padding(Sizes.FieldPadding),
            verticalArrangement = Arrangement.spacedBy(Sizes.Padding),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(Sizes.Padding)) {
                OwnPicture(state, own, support?.avatar != false)
                Column(
                    Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(Sizes.Gap),
                ) {
                    if (support?.displayName != false) {
                        Field(editor.name, "Display name")
                    } else {
                        Text(own.name.orEmpty(), style = LocalType.current.strong)
                    }
                    if (support?.pronouns == true) {
                        Field(editor.pronouns, "Pronouns, like they/them", keyboard = Keyboards.Name)
                    }
                    SelectionContainer {
                        Text(own.userId, style = LocalType.current.small, lines = 2)
                    }
                }
            }
            if (support?.banner == true) {
                Separator()
                OwnBanner(state, own)
            }
            if (support?.presence != false) {
                Separator()
                PresenceRows(own.presence) { client.profile(ProfileCommand.SetPresence(it, own.status)) }
                Field(editor.status, "What are you up to?")
            }
            if (support?.timeZone == true) {
                Separator()
                Column {
                    SwitchRow(
                        "Show my local time",
                        editor.showsTime,
                        { editor.showsTime = it },
                        detail = "People see what time it is for you.",
                    )
                    if (editor.showsTime) {
                        Field(editor.timeZone, "Europe/Rome", keyboard = Keyboards.Url)
                    }
                    editor.problem?.let { Note(it, color = Palette.Error) }
                }
            }
        }
    }
}

@Composable
private fun OwnPicture(state: AppState, own: OwnProfile, editable: Boolean) {
    val send = { change: AvatarChange -> state.client.profile(ProfileCommand.SetAvatar(change)) }
    val pick = rememberPicturePicker(state) { send(AvatarChange.Set(it)) }
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        val change = Modifier
            .clip(avatarShape())
            .clickable(role = Role.Button, onClick = pick)
            .semantics { contentDescription = "Change picture" }
        Avatar(own.userId, own.avatar, PortraitSize, if (editable) change else Modifier)
        if (editable && own.avatar != null) {
            Box(
                Modifier
                    .defaultMinSize(Sizes.Row, Sizes.Row)
                    .clip(Shapes.Small)
                    .clickable(role = Role.Button) { send(AvatarChange.Remove) },
                contentAlignment = Alignment.Center,
            ) { Text("Remove", style = LocalType.current.small, color = Palette.TextSecondary) }
        }
    }
}

@Composable
private fun OwnBanner(state: AppState, own: OwnProfile) {
    val send = { path: String? -> state.client.profile(ProfileCommand.SetBanner(path)) }
    val pick = rememberPicturePicker(state) { send(it) }
    Column(verticalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
        ListRow("Banner", detail = "A wide picture at the top of your profile.") {
            if (own.banner != null) {
                Button("Remove", { send(null) }, kind = ButtonKind.Quiet)
            }
            Button(if (own.banner == null) "Add" else "Change", pick)
        }
        own.banner?.let { Banner(it) }
    }
}

@Composable
private fun SaveBar(onReset: () -> Unit, onSave: () -> Unit) = Column(
    Modifier
        .fillMaxWidth()
        .background(Palette.Surface),
) {
    Separator()
    Row(
        Modifier
            .fillMaxWidth()
            .navigationBarsPadding()
            .padding(Sizes.Gap),
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap, Alignment.End),
    ) {
        Button("Reset", onReset, kind = ButtonKind.Quiet)
        Button("Save", onSave, kind = ButtonKind.Primary)
    }
}
