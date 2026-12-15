package dev.alessiodam.kith.calls

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.defaultMinSize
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
import androidx.compose.ui.graphics.Color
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
    if (model.state?.moving == true) {
        return "Moving the call here"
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
    Bar(Modifier.clickable(onClickLabel = "Open the call") { model.show(true) }) {
        Glyph(Icons.Volume, color = Palette.Live)
        Names(state.placeName(call.roomId), callStatus(model), Palette.Live)
        Row {
            IconButton(
                if (call.muted) Icons.MicrophoneOff else Icons.Microphone,
                if (call.muted) "Unmute" else "Mute",
                model::toggleMute,
                color = if (call.muted) Palette.Error else Palette.Text,
            )
            IconButton(Icons.HangUp, "Disconnect", state.client::leaveCall, color = Palette.Error)
        }
    }
}

@Composable
fun RowScope.Names(title: String, detail: String, color: Color = Palette.TextSecondary) = Column(
    Modifier
        .weight(1f)
        .padding(vertical = Sizes.Gap),
) {
    Line(title, color = Palette.TextBright)
    Line(detail, style = LocalType.current.label, color = color)
}

@Composable
fun Bar(modifier: Modifier, content: @Composable RowScope.() -> Unit) = Row(
    Modifier
        .fillMaxWidth()
        .background(Palette.Field)
        .then(modifier)
        .statusBarsPadding()
        .defaultMinSize(minHeight = Sizes.Header)
        .padding(start = Sizes.Padding, end = Sizes.Gap),
    horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding),
    verticalAlignment = Alignment.CenterVertically,
    content = content,
)
