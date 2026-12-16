package dev.alessiodam.kith.picker

import dev.alessiodam.kith.core.Gif
import dev.alessiodam.kith.core.GifCommand
import dev.alessiodam.kith.core.Image
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody

class ChatGif(val url: String, val add: GifCommand)

fun gifOf(image: Image) = ChatGif(
    image.media.key,
    GifCommand.FavoriteMedia(image.media, image.width ?: 0u, image.height ?: 0u),
)

fun gifIn(message: Message, linked: Gif?): ChatGif? {
    val image = (message.body as? MessageBody.Image)?.value
    return when {
        !message.id.sent -> null
        image != null -> gifOf(image).takeIf { !image.media.hidden }
        else -> linked?.let { ChatGif(it.url, GifCommand.SetFavorite(listOf(it), true)) }
    }
}
