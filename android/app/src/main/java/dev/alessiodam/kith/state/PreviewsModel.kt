package dev.alessiodam.kith.state

import android.graphics.drawable.Drawable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.staticCompositionLocalOf
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.Embed
import dev.alessiodam.kith.core.Gif
import dev.alessiodam.kith.core.GifCommand
import dev.alessiodam.kith.core.LinkPreview
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.parseLink
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private const val MAX_KEPT = 256
private const val IMAGE_WIDTH = 1080

val LocalPreviews = staticCompositionLocalOf<PreviewsModel?> { null }

class Preview(
    val url: String,
    val site: String?,
    val title: String?,
    val description: String?,
    val picture: Drawable?,
    val media: MediaRef?,
    val width: UInt?,
    val height: UInt?,
    val gif: Gif?,
)

@Stable
class PreviewsModel(
    private val client: ClientInterface,
    private val scope: CoroutineScope,
    private val preferences: Preferences,
    private val roomIsEncrypted: () -> Boolean,
) {
    private val ready = mutableStateMapOf<String, Preview>()
    private val asked = HashSet<String>()

    fun get(url: String): Preview? = if (preferences.now.linkPreviews) ready[url] else null

    fun load(url: String) {
        if (!preferences.now.linkPreviews || url in asked || parseLink(url) != null) {
            return
        }
        if (asked.size > MAX_KEPT) {
            asked.clear()
            ready.clear()
        }
        asked.add(url)
        client.gifs(GifCommand.LoadEmbed(url))
    }

    fun embedLoaded(url: String, embed: Embed?) {
        if (embed == null) {
            if (!roomIsEncrypted() || preferences.now.encryptedLinkPreviews) {
                client.previewLink(url)
            }
            return
        }
        scope.launch {
            val picture = withContext(Dispatchers.Default) {
                embed.image?.let { decode(it, IMAGE_WIDTH) }
            }
            val source = embed.imageUrl
            ready[url] = Preview(
                embed.url,
                embed.site,
                embed.title,
                embed.description,
                picture,
                null,
                embed.width.takeIf { it > 0u },
                embed.height.takeIf { it > 0u },
                if (embed.mediaOnly && picture != null && source != null) {
                    Gif(embed.url, source, embed.width, embed.height, null, false, null)
                } else {
                    null
                },
            )
        }
    }

    fun linkPreviewed(url: String, preview: LinkPreview?) {
        if (preview != null && (preview.title != null || preview.image != null)) {
            ready[url] = Preview(
                url,
                preview.site,
                preview.title,
                preview.description,
                null,
                preview.image,
                preview.width,
                preview.height,
                null,
            )
        }
    }
}
