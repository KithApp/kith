package dev.alessiodam.kith.ui

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes

private const val PERIOD_MS = 900
private const val FADED = 0.45f
private const val MESSAGE_ROWS = 8
private val BarHeight = 12.dp
private val DotSize = 8.dp
private val Widths = floatArrayOf(0.8f, 0.5f, 0.65f, 0.35f)

@Composable
private fun Modifier.pulsing(): Modifier {
    val transition = rememberInfiniteTransition(label = "waiting")
    val alpha = transition.animateFloat(
        FADED,
        1f,
        infiniteRepeatable(tween(PERIOD_MS), RepeatMode.Reverse),
        label = "alpha",
    )
    return graphicsLayer { this.alpha = alpha.value }
}

@Composable
fun Dots(modifier: Modifier = Modifier) {
    Row(
        modifier
            .pulsing()
            .semantics { contentDescription = "Loading" },
        horizontalArrangement = Arrangement.spacedBy(DotSize),
    ) {
        repeat(3) {
            Box(
                Modifier
                    .size(DotSize)
                    .background(Palette.Dim),
            )
        }
    }
}

@Composable
fun MessageSkeleton(modifier: Modifier = Modifier) {
    Column(
        modifier
            .fillMaxWidth()
            .pulsing()
            .semantics { contentDescription = "Loading messages" }
            .padding(Sizes.Padding),
        verticalArrangement = Arrangement.spacedBy(Sizes.Padding),
    ) {
        repeat(MESSAGE_ROWS) { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(Sizes.FieldPadding)) {
                Box(
                    Modifier
                        .size(Sizes.AvatarTimeline)
                        .background(Palette.Field, Shapes.Small),
                )
                Column(verticalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
                    Bar(0.25f)
                    Bar(Widths[row % Widths.size])
                }
            }
        }
    }
}

@Composable
private fun Bar(width: Float) {
    Box(
        Modifier
            .fillMaxWidth(width)
            .height(BarHeight)
            .background(Palette.Field, Shapes.Small),
    )
}
