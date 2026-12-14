package dev.alessiodam.kith.state

import android.graphics.ImageDecoder
import android.util.LruCache
import androidx.compose.runtime.Stable
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import dev.alessiodam.kith.core.MediaRef
import java.io.File
import java.io.IOException
import java.nio.ByteBuffer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private const val CAPACITY_BYTES = 12 * 1024 * 1024
private const val THUMBNAIL = 96
private const val LARGE_THUMBNAIL = 256

val LocalAvatars = staticCompositionLocalOf<Avatars?> { null }

@Stable
class Avatars(
    private val scope: CoroutineScope,
    private val request: (MediaRef, UInt) -> Unit,
) {
    private val pictures = object : LruCache<Pair<String, Int>, ImageBitmap>(CAPACITY_BYTES) {
        override fun sizeOf(key: Pair<String, Int>, value: ImageBitmap) =
            value.width * value.height * Int.SIZE_BYTES
    }
    private val asked = HashSet<Pair<String, Int>>()
    private val loaded = mutableIntStateOf(0)

    fun get(media: MediaRef, pixels: Int): ImageBitmap? {
        loaded.intValue
        return pictures[media.key to thumbnail(pixels)]
    }

    fun load(media: MediaRef, pixels: Int) {
        val key = media.key to thumbnail(pixels)
        if (pictures[key] == null && asked.add(key)) {
            request(media, key.second.toUInt())
        }
    }

    fun finished(key: String, size: UInt, bytes: ByteArray?) {
        val entry = key to size.toInt()
        if (bytes == null) {
            return
        }
        scope.launch {
            val picture = withContext(Dispatchers.Default) { decodeSmall(bytes, entry.second) }
            asked.remove(entry)
            if (picture != null) {
                pictures.put(entry, picture)
                loaded.intValue += 1
            }
        }
    }

    fun forgetFailed() = asked.clear()

    private fun thumbnail(pixels: Int) = if (pixels <= THUMBNAIL * 2) THUMBNAIL else LARGE_THUMBNAIL
}

fun decodeSmall(bytes: ByteArray, size: Int) =
    decodeSmall(ImageDecoder.createSource(ByteBuffer.wrap(bytes)), size)

fun decodeSmall(file: File, size: Int) = decodeSmall(ImageDecoder.createSource(file), size)

private fun decodeSmall(source: ImageDecoder.Source, size: Int): ImageBitmap? = try {
    ImageDecoder.decodeBitmap(source) { decoder, info, _ ->
        val smallest = minOf(info.size.width, info.size.height)
        decoder.setTargetSampleSize((smallest / size).coerceAtLeast(1))
    }.asImageBitmap()
} catch (_: IOException) {
    null
}
