package dev.alessiodam.kith.calls

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.CallConnection
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Line
import kotlinx.coroutines.delay

private const val SECOND_MS = 1000L

@Composable
fun callStatus(model: CallModel): String {
    var now by remember { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    val started = model.startedAt
    LaunchedEffect(started) {
        while (started != null) {
            now = SystemClock.elapsedRealtime()
            delay(SECOND_MS - (now - started).mod(SECOND_MS))
        }
    }
    return when (model.state?.connection) {
        CallConnection.CONNECTING -> "Connecting"
        CallConnection.RECONNECTING -> "Reconnecting"
        else -> if (started == null) "Connected" else callLength((now - started) / SECOND_MS)
    }
}

@Composable
fun CallBar(state: AppState) {
    val model = state.call
    val call = model.state ?: return
    Row(
        Modifier
            .fillMaxWidth()
            .background(Palette.Field)
            .clickable(onClickLabel = "Open the call") { model.show(true) }
            .statusBarsPadding()
            .padding(start = Sizes.Padding, end = Sizes.Gap / 2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
    ) {
        Glyph(Icons.Volume, color = Palette.Live)
        Line(state.placeName(call.roomId), Modifier.weight(1f, fill = false))
        Line(
            callStatus(model),
            Modifier.weight(1f),
            style = LocalType.current.label,
            color = Palette.Live,
        )
        IconButton(
            if (call.muted) Icons.MicrophoneOff else Icons.Microphone,
            if (call.muted) "Unmute" else "Mute",
            model::toggleMute,
            color = if (call.muted) Palette.Error else Palette.Text,
        )
        IconButton(Icons.HangUp, "Disconnect", state.client::leaveCall, color = Palette.Error)
    }
}
