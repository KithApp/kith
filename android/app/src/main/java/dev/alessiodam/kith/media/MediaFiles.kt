package dev.alessiodam.kith.media

import android.content.Context
import androidx.compose.runtime.Stable
import androidx.compose.runtime.mutableStateMapOf
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.MediaCommand
import dev.alessiodam.kith.core.MediaEvent
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.device.media.ClipPlayer
import dev.alessiodam.kith.device.media.openElsewhere
import dev.alessiodam.kith.device.media.saveForUser
import dev.alessiodam.kith.device.media.share
import dev.alessiodam.kith.ui.Toasts
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

enum class Use { Save, Share, Open, Play }

@Stable
class MediaFiles(
    private val context: Context,
    private val client: ClientInterface,
    private val toasts: Toasts,
    private val scope: CoroutineScope,
) {
    val player by lazy { ClipPlayer(context, scope) }
    val loading = mutableStateMapOf<String, Float>()
    private val waiting = HashMap<String, Pair<Use, String>>()
    private val open = HashMap<String, File>()

    fun use(media: MediaRef, name: String, use: Use) {
        val file = open[media.key]
        if (file != null) {
            take(media.key, file, name, use)
            return
        }
        if (waiting.put(media.key, use to name) == null) {
            loading[media.key] = 0f
            client.media(MediaCommand.Open(media))
        }
    }

    fun handle(event: MediaEvent) {
        when (event) {
            is MediaEvent.Progress -> event.total?.takeIf { it > 0uL }?.let { total ->
                if (event.key in loading) {
                    loading[event.key] = event.received.toFloat() / total.toFloat()
                }
            }
            is MediaEvent.Opened -> {
                loading.remove(event.key)
                val file = File(event.path)
                open[event.key] = file
                waiting.remove(event.key)?.let { (use, name) -> take(event.key, file, name, use) }
            }
            is MediaEvent.Failed -> {
                loading.remove(event.key)
                if (waiting.remove(event.key) != null) {
                    toasts.error(event.error.message)
                }
            }
            is MediaEvent.Saved -> Unit
        }
    }

    fun close() {
        if (open.isEmpty()) {
            return
        }
        player.stop()
        open.keys.forEach { client.media(MediaCommand.Close(it)) }
        open.clear()
    }

    private fun take(key: String, file: File, name: String, use: Use) {
        when (use) {
            Use.Play -> player.play(key, file)
            Use.Save -> act("Couldn't save the file. Check the free space of your phone.") {
                (saveForUser(context, file, name) != null)
                    .also { if (it) toasts.info("Saved to your phone.") }
            }
            Use.Share -> act("Couldn't share the file.") { share(context, file, name) }
            Use.Open -> act("There is no app on this phone that opens this file.") {
                openElsewhere(context, file, name)
            }
        }
    }

    private fun act(problem: String, action: suspend () -> Boolean) {
        scope.launch {
            if (!action()) {
                toasts.error(problem)
            }
        }
    }
}
