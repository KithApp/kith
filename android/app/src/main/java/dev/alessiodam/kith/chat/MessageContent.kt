package dev.alessiodam.kith.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.chat.text.RichTextView
import dev.alessiodam.kith.core.Deletion
import dev.alessiodam.kith.core.File
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.core.SendState
import dev.alessiodam.kith.media.Use
import dev.alessiodam.kith.theme.Icon
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Text

private val CardWidth = 420.dp

@Composable
fun MessageContent(row: ChatRow.Text, revealed: Set<Int>) {
    val message = row.message
    val color = when {
        message.state == SendState.SENDING -> Palette.Dim
        message.state == SendState.FAILED -> Palette.Error
        message.notice -> Palette.TextSecondary
        else -> Palette.Text
    }
    val preview = linkPreview(row.link)
    val onlyLink = preview?.gif != null && plainOf(message).trim() == preview.url
    row.text?.takeIf { !onlyLink }?.let { RichTextView(it, revealed, LocalType.current.body.copy(color = color)) }
    when (val body = message.body) {
        is MessageBody.Text -> Unit
        is MessageBody.Image -> PictureAttachment(body.value)
        is MessageBody.Video -> VideoAttachment(body.value)
        is MessageBody.Audio -> AudioCard(body.value, LocalChatActions.current.files)
        is MessageBody.File -> FileCard(body.value)
        is MessageBody.Poll -> PollCard(body.value, message.id, message.own)
        is MessageBody.Location -> {
            val links = LocalUriHandler.current
            val open = body.place?.let { place -> { links.openUri(mapLink(place)) } }
            Card(Icons.MapMarker, body.text, "Opens openstreetmap.org", open)
        }
        is MessageBody.Undecryptable -> Muted(undecryptableText(body.value))
        is MessageBody.Redacted -> Muted(deletedText(body.value, message))
        MessageBody.Unsupported -> Muted("Kith can't show this message.")
    }
    preview?.let { LinkCard(it) }
}

private fun deletedText(deletion: Deletion, message: Message): String {
    val by = deletion.by?.takeIf { it != message.senderId }
    val text = when {
        by != null -> "Deleted by ${localPart(by)}."
        message.own -> "You deleted this message."
        else -> "Message deleted."
    }
    val reason = deletion.reason?.trim().orEmpty()
    return if (reason.isEmpty()) text else "$text Reason: $reason"
}

@Composable
private fun Muted(text: String) = Text(text, color = Palette.Muted)

@Composable
private fun FileCard(file: File) {
    val actions = LocalChatActions.current
    val progress = actions.files.loading[file.media.key]
    val detail = progress?.let { "Loading ${(it * 100).toInt()}%" } ?: sizeLabel(file.size)
    Card(Icons.File, file.name, detail, { actions.useFile(file.media, file.name, Use.Open) }) {
        IconButton(
            Icons.Download,
            "Save ${file.name}",
            { actions.useFile(file.media, file.name, Use.Save) },
        )
    }
}

@Composable
fun Card(
    icon: Icon,
    title: String,
    detail: String,
    onClick: (() -> Unit)?,
    trailing: @Composable () -> Unit = {},
) {
    Row(
        Modifier
            .padding(top = Sizes.Gap / 2)
            .widthIn(max = CardWidth)
            .clip(Shapes.Small)
            .background(Palette.Field)
            .then(onClick?.let { Modifier.messageTap(onTap = it) } ?: Modifier)
            .defaultMinSize(minHeight = Sizes.Row)
            .padding(start = Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Glyph(icon)
        Column(
            Modifier
                .weight(1f, fill = false)
                .padding(vertical = Sizes.Gap)
                .padding(end = Sizes.FieldPadding),
        ) {
            Text(title, lines = 2)
            if (detail.isNotEmpty()) {
                Text(detail, style = LocalType.current.small)
            }
        }
        trailing()
    }
}
