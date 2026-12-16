package dev.alessiodam.kith.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.localPart
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.rooms.InviteRow
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.LocalBlocks
import dev.alessiodam.kith.state.openRoom
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.ListPane
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SectionLabel
import dev.alessiodam.kith.ui.SpaceTile
import dev.alessiodam.kith.ui.Text

@Composable
fun InvitesPage(state: AppState, onBack: () -> Unit) {
    val (direct, rooms) = state.rooms.view.navigation.invites.partition { it.room.direct }
    ListPane("Invites", onBack) {
        if (direct.isEmpty() && rooms.isEmpty()) {
            item("none") { Note("No invites right now.") }
        }
        listOf("Direct messages" to direct, "Rooms and spaces" to rooms).forEach { (title, shown) ->
            if (shown.isNotEmpty()) {
                item(title) { SectionLabel(title) }
                items(shown, { it.room.id }) { Invite(state, it) }
            }
        }
    }
}

@Composable
private fun Invite(state: AppState, invite: InviteRow) {
    val room = invite.room
    val from = invite.inviter?.let { shownName(it, localPart(it)) }
    val blocked = LocalBlocks.current?.let { blocks ->
        invite.inviter?.let(blocks::person) ?: blocks.room(room.id)
    }
    Column(
        Modifier.padding(Sizes.FieldPadding),
        verticalArrangement = Arrangement.spacedBy(Sizes.Gap),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (state.rooms.room(room.id)?.isSpace == true) {
                SpaceTile(room.name, room.avatar, open = false)
            } else {
                Avatar(room.directUser ?: room.id, room.avatar, Sizes.AvatarRail)
            }
            Column {
                Text(room.name, style = LocalType.current.strong, lines = 2)
                Text(
                    if (from == null) invite.kind else "${invite.kind}, from $from",
                    style = LocalType.current.label,
                    color = Palette.Muted,
                )
            }
        }
        blocked?.let { Text(it, style = LocalType.current.label, color = Palette.Error) }
        if (room.id in state.rooms.view.joining) {
            Line("Joining", color = Palette.Muted)
            return@Column
        }
        Row(horizontalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
            Button("Accept", { state.openRoom(room.id) }, kind = ButtonKind.Primary)
            Button(
                "Decline",
                { state.client.changeMembership(MembershipChange.Leave(room.id)) },
            )
        }
    }
}
