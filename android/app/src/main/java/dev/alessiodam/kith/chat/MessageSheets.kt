package dev.alessiodam.kith.chat

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.chat.text.Emoticon
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.Revision
import dev.alessiodam.kith.core.RoomRights
import dev.alessiodam.kith.core.RoomSummary
import dev.alessiodam.kith.members.MembersModel
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.PeopleModel
import dev.alessiodam.kith.state.allows
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.Spinner
import dev.alessiodam.kith.ui.Text

private const val TALL = 0.8f
private val ReactionSize = 24.dp

@Composable
fun ReactionsSheet(
    message: Message,
    people: PeopleModel,
    members: MembersModel?,
    onOpen: (String, String) -> Unit,
    onClosed: () -> Unit,
) {
    Sheet(onClosed, title = "Reactions") { sheet ->
        message.reactions.forEach { reaction ->
            Row(
                Modifier.padding(horizontal = Sizes.FieldPadding, vertical = Sizes.Gap),
                horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val media = reaction.media
                if (media == null) {
                    Text(reaction.key, style = LocalType.current.title)
                } else if (media.hidden) {
                    Glyph(Icons.Image, size = ReactionSize, label = "Hidden picture")
                } else {
                    Box(Modifier.size(ReactionSize)) { Emoticon(media, "emoji") }
                }
                Text(reaction.count.toString(), color = Palette.TextSecondary)
            }
            reaction.senders.forEach { userId ->
                val member = members?.find(userId)
                val name = people.name(userId, member?.name ?: localPart(userId))
                ListRow(
                    if (userId == people.userId) "You" else name,
                    onClick = { sheet.close { onOpen(userId, name) } },
                    leading = { Avatar(userId, member?.avatar, Sizes.AvatarList) },
                )
            }
        }
    }
}

@Composable
fun EditsSheet(revisions: List<Revision>?, clock: Clock, onClosed: () -> Unit) {
    Sheet(onClosed, title = "Edit history") {
        Note("Every version of this message, the first one on top.")
        if (revisions == null) {
            Spinner(Modifier.padding(Sizes.Padding))
        }
        SelectionContainer {
            Column {
                revisions?.forEach { revision ->
                    Column(Modifier.padding(Sizes.FieldPadding)) {
                        Text(clock.moment(revision.timestampMs), style = LocalType.current.small)
                        Text(revision.text)
                    }
                }
            }
        }
    }
}

@Composable
fun SourceSheet(json: String?, onCopy: (String) -> Unit, onClosed: () -> Unit) {
    Sheet(onClosed, title = "Message source") { sheet ->
        Note("The event as your homeserver sent it, after decryption.")
        if (json == null) {
            Spinner(Modifier.padding(Sizes.Padding))
            return@Sheet
        }
        SelectionContainer {
            Text(
                json,
                Modifier
                    .horizontalScroll(rememberScrollState())
                    .padding(Sizes.FieldPadding),
                style = LocalType.current.code,
            )
        }
        Button("Copy", { sheet.close { onCopy(json) } }, Modifier.padding(Sizes.FieldPadding))
    }
}

@Composable
fun RoomPickerSheet(
    state: AppState,
    title: String,
    onPick: (RoomSummary) -> Unit,
    onClosed: () -> Unit,
) {
    val input = rememberTextFieldState()
    val wanted = input.trimmed()
    val people = state.people
    Sheet(onClosed, title = title, scrolls = false) { sheet ->
        Column(
            Modifier.fillMaxHeight(TALL),
            verticalArrangement = Arrangement.spacedBy(Sizes.Gap),
        ) {
            Field(input, "Forward to which room?", keyboard = Keyboards.Search, icon = Icons.Search)
            LazyColumn {
                val found = state.rooms.all.filter {
                    !it.isSpace && !it.invited && !it.knocked && it.replacedBy == null &&
                        it.rights.allows(RoomRights::sendMessages)
                }
                    .map { it to (it.directUser?.let { user -> people.name(user, it.name) } ?: it.name) }
                    .filter { it.second.contains(wanted, ignoreCase = true) }
                items(found, { it.first.id }) { (room, name) ->
                    ListRow(
                        name,
                        onClick = { sheet.close { onPick(room) } },
                        leading = {
                            if (room.isDirect) {
                                Avatar(room.directUser ?: room.id, room.avatar, Sizes.AvatarList)
                            } else {
                                Glyph(Icons.Channel)
                            }
                        },
                    )
                }
            }
        }
    }
}
