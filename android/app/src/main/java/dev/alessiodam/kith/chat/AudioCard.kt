package dev.alessiodam.kith.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.core.Audio
import dev.alessiodam.kith.device.media.Playback
import dev.alessiodam.kith.media.MediaFiles
import dev.alessiodam.kith.media.PlayButton
import dev.alessiodam.kith.media.Seeker
import dev.alessiodam.kith.media.Use
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Line

private val CardWidth = 360.dp
private val BarWidth = 3.dp
private val BarGap = 2.dp
private val WaveHeight = 32.dp
private val SmallestBar = 2.dp
private const val LOUDEST = 1024f
private val Speeds = listOf(1f, 1.5f, 2f)

@Composable
fun AudioCard(audio: Audio, files: MediaFiles) {
    val playback by files.player.playback.collectAsState()
    val current = playback?.takeIf { it.key == audio.media.key }
    var speed by remember { mutableFloatStateOf(1f) }
    Row(
        Modifier
            .padding(top = Sizes.Gap / 2)
            .widthIn(max = CardWidth)
            .fillMaxWidth()
            .clip(Shapes.Small)
            .background(Palette.Field),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        PlayButton(current) {
            if (current == null) {
                files.use(audio.media, audio.name, Use.Play)
                files.player.setSpeed(speed)
            } else {
                files.player.toggle()
            }
        }
        Column(Modifier.weight(1f)) {
            if (!audio.voice) {
                Line(audio.name, Modifier.padding(top = Sizes.Gap / 2))
            }
            val waveform = audio.waveform
            if (audio.voice && !waveform.isNullOrEmpty()) {
                Waveform(waveform, current, files)
            } else if (current != null) {
                Seeker(current) { files.player.seek(it) }
            }
            Line(
                timeText(audio, current),
                Modifier.padding(bottom = Sizes.Gap / 2),
                style = LocalType.current.small,
            )
        }
        if (audio.voice) {
            Box(
                Modifier
                    .defaultMinSize(Sizes.Row, Sizes.Row)
                    .clickable(onClickLabel = "Change the speed") {
                        speed = Speeds[(Speeds.indexOf(speed) + 1) % Speeds.size]
                        files.player.setSpeed(speed)
                    },
                contentAlignment = Alignment.Center,
            ) {
                Line(
                    if (speed % 1f == 0f) "${speed.toInt()}x" else "${speed}x",
                    style = LocalType.current.label,
                )
            }
        } else {
            IconButton(
                Icons.Download,
                "Save ${audio.name}",
                { files.use(audio.media, audio.name, Use.Save) },
            )
        }
    }
}

private fun timeText(audio: Audio, playback: Playback?): String {
    val length = playback?.durationMs?.toULong() ?: audio.durationMs
    return when {
        playback?.failed == true -> "Kith can't play this file."
        playback != null ->
            durationLabel(playback.positionMs.coerceAtLeast(0).toULong()) + " / " +
                durationLabel(length)
        audio.voice -> durationLabel(length)
        else -> listOf(durationLabel(length), sizeLabel(audio.size))
            .filter { it.isNotEmpty() }
            .joinToString()
    }
}

@Composable
private fun Waveform(levels: List<UShort>, playback: Playback?, files: MediaFiles) {
    val length = playback?.durationMs ?: 0L
    val played = if (length > 0) (playback?.positionMs ?: 0L).toFloat() / length else 0f
    Box(
        Modifier
            .padding(top = Sizes.Gap / 2)
            .fillMaxWidth()
            .height(WaveHeight)
            .pointerInput(length) {
                if (length > 0) {
                    detectTapGestures { files.player.seek((it.x / size.width * length).toLong()) }
                }
            }
            .drawBehind {
                val step = (BarWidth + BarGap).toPx()
                val count = (size.width / step).toInt().coerceAtLeast(1)
                repeat(count) { index ->
                    val level = levels[index * levels.size / count].toFloat() / LOUDEST
                    val height = (level.coerceIn(0f, 1f) * size.height)
                        .coerceAtLeast(SmallestBar.toPx())
                    val done = index.toFloat() / count < played
                    drawRoundRect(
                        if (done) Palette.Text else Palette.Dim,
                        Offset(index * step, (size.height - height) / 2),
                        Size(BarWidth.toPx(), height),
                        CornerRadius(BarWidth.toPx() / 2),
                    )
                }
            },
    )
}
