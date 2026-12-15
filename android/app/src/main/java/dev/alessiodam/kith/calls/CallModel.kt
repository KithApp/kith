package dev.alessiodam.kith.calls

import android.os.SystemClock
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import dev.alessiodam.kith.core.CallElsewhere
import dev.alessiodam.kith.core.CallState
import dev.alessiodam.kith.core.CameraResolution
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.DeviceChoice
import dev.alessiodam.kith.state.Choices

val LocalCall = staticCompositionLocalOf<CallModel?> { null }

@Stable
class CallModel(
    private val client: ClientInterface,
    val volumes: Volumes,
    val sounds: SoundboardModel,
) {
    var state by mutableStateOf<CallState?>(null)
        private set
    var open by mutableStateOf(false)
        private set
    var small by mutableStateOf(false)
    var startedAt by mutableStateOf<Long?>(null)
        private set
    var focused by mutableStateOf<String?>(null)
    var elsewhere by mutableStateOf<CallElsewhere?>(null)
    private var muted = false
    private var deafened = false
    private var shownVideo = true
    private var visible = true

    fun update(next: CallState?) {
        val before = state
        val starts = next != null && next.roomId != before?.roomId
        if (starts || next == null) {
            startedAt = null
            focused = null
            shownVideo = true
            sounds.reset()
            open = starts
        }
        if (next != null) {
            if (startedAt == null) {
                startedAt = next.connectedAt?.let { SystemClock.elapsedRealtime() - it.toLong() }
            }
            if (starts) {
                restoreAudio(next)
            }
            dropStaleFocus(next)
        }
        state = next
        syncVideo()
    }

    fun show(shown: Boolean) {
        open = shown
        syncVideo()
    }

    fun appShown(shown: Boolean) {
        visible = shown
        syncVideo()
    }

    fun watch(device: String, watch: Boolean) {
        client.watchStream(device, watch)
        focused = if (watch) screenKey(device) else null
    }

    fun toggleMute() {
        val now = state ?: return
        muted = !now.muted
        client.setMuted(muted)
    }

    fun toggleDeafen() {
        val now = state ?: return
        deafened = !now.deafened
        client.setDeafened(deafened)
    }

    fun apply(choices: Choices) = client.setCallDevices(
        DeviceChoice(
            null,
            null,
            null,
            CameraResolution.P720,
            choices.inputVolume.toUInt(),
            choices.outputVolume.toUInt(),
            choices.noiseSuppression,
        ),
    )

    fun voice(roomId: String, userId: String): Voice? = state
        ?.takeIf { it.roomId == roomId }
        ?.participants
        ?.filter { it.userId == userId }
        ?.let(::voiceOf)

    private fun restoreAudio(next: CallState) {
        if (deafened && !next.deafened) {
            client.setDeafened(true)
        } else if (muted && !next.muted) {
            client.setMuted(true)
        }
    }

    private fun dropStaleFocus(next: CallState) {
        if (tiles(next).none { it.key == focused }) {
            focused = null
        }
    }

    private fun syncVideo() {
        if (state == null) {
            return
        }
        val shown = open && visible
        if (shown != shownVideo) {
            shownVideo = shown
            client.showVideo(shown)
        }
    }
}
