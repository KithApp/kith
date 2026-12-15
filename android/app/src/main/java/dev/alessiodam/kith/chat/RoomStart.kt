package dev.alessiodam.kith.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.core.RoomSummary
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Page
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Text

private val TextWidth = 420.dp

@Composable
fun RoomStart(state: AppState, room: RoomSummary, modifier: Modifier = Modifier) {
    val name = room.directUser?.let { shownName(it, room.name) } ?: room.name
    val alone = room.joinedMembers <= 1uL
    Box(
        modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(Sizes.Padding),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            Modifier.widthIn(max = TextWidth),
            verticalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
        ) {
            Avatar(room.directUser ?: room.id, room.avatar, Sizes.AvatarCard)
            Text(
                if (room.isDirect) {
                    "This is the start of your conversation with $name"
                } else {
                    "Welcome to $name"
                },
                style = LocalType.current.title,
            )
            if (room.topic.isNotEmpty()) {
                Text(room.topic, color = Palette.TextSecondary)
            }
            Text(
                when {
                    room.replacedBy != null ->
                        "Nothing was written here before the room was replaced."
                    alone ->
                        "You are the only one here, so nobody else sees new messages. Invite someone or leave the room."
                    else -> "This is the beginning of the room. Send the first message below."
                },
                color = Palette.Muted,
            )
            if (alone && !room.isDirect) {
                Button(
                    "Invite people",
                    { state.page = Page.Invite(room.id) },
                    icon = Icons.AccountPlus,
                )
            }
        }
    }
}

@Composable
fun ReplacedBanner(state: AppState, room: RoomSummary) {
    Row(
        Modifier
            .fillMaxWidth()
            .background(Palette.Field)
            .navigationBarsPadding()
            .padding(Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            "This room has been replaced. The conversation goes on in the new one.",
            Modifier.weight(1f),
            style = LocalType.current.label,
        )
        Button(
            "Go there",
            { state.client.changeMembership(MembershipChange.FollowUpgrade(room.id)) },
            kind = ButtonKind.Primary,
        )
    }
}
