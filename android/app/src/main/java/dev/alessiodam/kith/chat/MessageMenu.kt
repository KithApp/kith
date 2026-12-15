package dev.alessiodam.kith.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.chat.text.Emoticon
import dev.alessiodam.kith.core.Emoji
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.theme.Icon
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Separator
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.fixedSize
import dev.alessiodam.kith.ui.withColorCross

private val QuickSize = 48.dp
private val QuickGlyph = 24.dp

enum class MessageAction(val icon: Icon, val label: String, val danger: Boolean = false) {
    Reply(Icons.Reply, "Reply"),
    OpenThread(Icons.Thread, "Open thread"),
    CreateThread(Icons.Thread, "Create thread"),
    Edit(Icons.Edit, "Edit message"),
    CopyText(Icons.Copy, "Copy text"),
    SelectText(Icons.Quote, "Select text"),
    Favorite(Icons.StarOutline, "Add to favorites"),
    Unfavorite(Icons.Star, "Remove from favorites"),
    CopyEmoji(Icons.ImagePlus, "Save emoji or sticker"),
    Forward(Icons.Forward, "Forward"),
    Quote(Icons.Image, "Quote as image"),
    Readers(Icons.CheckAll, "Read by"),
    CopyLink(Icons.Link, "Copy message link"),
    Pin(Icons.Pin, "Pin message"),
    Unpin(Icons.PinOff, "Unpin message"),
    Source(Icons.Source, "View source"),
    Report(Icons.Flag, "Report message", danger = true),
    Delete(Icons.Delete, "Delete message", danger = true),
}

private val SheetActions = setOf(
    MessageAction.SelectText,
    MessageAction.CopyEmoji,
    MessageAction.Forward,
    MessageAction.Readers,
    MessageAction.Source,
    MessageAction.Report,
    MessageAction.Delete,
)

@Immutable
data class MenuRights(
    val canRedact: Boolean = false,
    val canPin: Boolean = false,
    val pinned: Boolean = false,
    val inThread: Boolean = false,
    val favorite: Boolean? = null,
)

val Message.replyable get() = body !is MessageBody.Redacted

fun messageActions(row: ChatRow.Text, rights: MenuRights): List<MessageAction> = buildList {
    val message = row.message
    val sent = message.id.sent
    val deleted = !message.replyable
    val poll = message.body as? MessageBody.Poll
    val hasText = row.text != null
    if (!deleted) {
        add(MessageAction.Reply)
    }
    if (sent && !rights.inThread && message.thread != null) {
        add(MessageAction.OpenThread)
    } else if (sent && !rights.inThread && !deleted) {
        add(MessageAction.CreateThread)
    }
    if (message.editable && (hasText || poll?.value?.ended == false)) {
        add(MessageAction.Edit)
    }
    if (hasText) {
        add(MessageAction.CopyText)
        add(MessageAction.SelectText)
    }
    when (rights.favorite) {
        true -> add(MessageAction.Unfavorite)
        false -> add(MessageAction.Favorite)
        null -> Unit
    }
    if (row.hasCustomEmoji()) {
        add(MessageAction.CopyEmoji)
    }
    if (!deleted && sent) {
        add(MessageAction.Forward)
    }
    if (hasText) {
        add(MessageAction.Quote)
    }
    if (sent && row.readByOthers) {
        add(MessageAction.Readers)
    }
    if (sent) {
        add(MessageAction.CopyLink)
    }
    if (sent && rights.canPin && rights.pinned) {
        add(MessageAction.Unpin)
    } else if (sent && rights.canPin && !deleted) {
        add(MessageAction.Pin)
    }
    if (sent) {
        add(MessageAction.Source)
    }
    if (!deleted) {
        if (sent && !message.own) {
            add(MessageAction.Report)
        }
        if (message.own || rights.canRedact) {
            add(MessageAction.Delete)
        }
    }
}

private fun ChatRow.Text.hasCustomEmoji() =
    (message.body as? MessageBody.Image)?.value?.sticker == true ||
        message.reactions.any { it.media != null } ||
        (message.body as? MessageBody.Text)?.rich?.blocks.orEmpty()
            .any { block -> block.spans.any { it.emoticon != null } }

@Composable
fun MessageMenu(
    row: ChatRow.Text,
    rights: MenuRights,
    quick: List<Emoji>,
    onReact: (Emoji) -> Unit,
    onMoreEmoji: () -> Unit,
    onAction: (MessageAction) -> Unit,
    onClosed: () -> Unit,
) {
    Sheet(onClosed) { sheet ->
        if (row.message.replyable) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = Sizes.Gap)
                    .padding(bottom = Sizes.Gap),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                quick.forEach { emoji ->
                    QuickTile(emoji.shortcode ?: emoji.key, { sheet.close { onReact(emoji) } }) {
                        QuickEmoji(emoji)
                    }
                }
                QuickTile("Another reaction", { sheet.step(onMoreEmoji) }) { Glyph(Icons.Add) }
            }
            Separator(Modifier.padding(bottom = Sizes.Gap / 2))
        }
        messageActions(row, rights).forEach { action ->
            val leave = if (action in SheetActions) sheet.step else sheet.close
            MenuRow(
                action.icon,
                action.label,
                { leave { onAction(action) } },
                danger = action.danger,
            )
        }
    }
}

@Composable
private fun QuickTile(label: String, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(
        Modifier
            .size(QuickSize)
            .clip(Shapes.Small)
            .background(Palette.Field)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { content() }
}

@Composable
private fun QuickEmoji(emoji: Emoji) {
    val media = emoji.media
    if (media == null) {
        BasicText(
            emoji.key.withColorCross(),
            style = LocalType.current.body.copy(fontSize = fixedSize(QuickGlyph)),
            softWrap = false,
        )
    } else {
        Emoticon(media, emoji.key, Modifier.size(QuickGlyph))
    }
}

@Composable
fun SelectTextSheet(text: String, onClosed: () -> Unit) {
    Sheet(onClosed, title = "Select text") {
        SelectionContainer {
            BasicText(
                text,
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = Sizes.Gap, vertical = Sizes.Gap),
                style = LocalType.current.body,
            )
        }
    }
}
