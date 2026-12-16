package dev.alessiodam.kith.chat

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.AnnotatedString
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.Text

@Composable
fun MessageEntry(
    senderId: String,
    senderName: String,
    avatar: MediaRef?,
    time: String,
    text: AnnotatedString,
    onClick: () -> Unit,
    place: String? = null,
    lines: Int = 3,
    trailing: @Composable () -> Unit = {},
    below: @Composable () -> Unit = {},
) {
    Row(
        Modifier
            .fillMaxWidth()
            .clip(Shapes.Small)
            .clickable(onClick = onClick)
            .padding(horizontal = Sizes.Gap, vertical = Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
    ) {
        Avatar(senderId, avatar, Sizes.AvatarTimeline)
        Column(
            Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(Sizes.Gap / 4),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
                Line(
                    shownName(senderId, senderName),
                    Modifier
                        .weight(1f, fill = false)
                        .alignByBaseline(),
                    style = LocalType.current.strong,
                    color = Palette.sender(senderId),
                )
                Line(time, Modifier.alignByBaseline(), style = LocalType.current.small)
            }
            place?.let { Line(it, style = LocalType.current.label, color = Palette.Muted) }
            Text(text, lines = lines)
            below()
        }
        trailing()
    }
}

private const val SMALL_MARK = "-# "

fun previewText(message: Message): String = when (val body = message.body) {
    is MessageBody.Text -> body.plain.lineSequence()
        .map { it.removePrefix(SMALL_MARK).trim() }
        .filter { it.isNotEmpty() && !it.startsWith("```") }
        .joinToString(" ")
    is MessageBody.Image -> plainOf(message).ifEmpty {
        if (body.value.sticker) "Sticker" else "Image"
    }
    is MessageBody.Video -> plainOf(message).ifEmpty { "Video" }
    is MessageBody.Audio -> plainOf(message).ifEmpty {
        if (body.value.voice) "Voice message" else body.value.name
    }
    is MessageBody.File -> plainOf(message).ifEmpty { body.value.name }
    is MessageBody.Gallery -> plainOf(message).ifEmpty { "Sent an album" }
    is MessageBody.Poll -> body.value.question
    is MessageBody.Location -> body.text
    is MessageBody.Undecryptable -> undecryptableText(body.value)
    is MessageBody.Redacted -> "Message deleted."
    MessageBody.Unsupported -> "Kith can't show this message."
}
