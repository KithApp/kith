package dev.alessiodam.kith.media

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import dev.alessiodam.kith.chat.DrawnPicture
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.state.LocalPictures
import dev.alessiodam.kith.state.Picture
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Dots
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.Text
import kotlin.math.abs

private const val MAX_ZOOM = 8f
private const val TAP_ZOOM = 3f
private const val DETAIL = 2
private const val CLOSE_AFTER = 0.18f

@Composable
fun PictureViewer(
    media: MediaRef,
    name: String,
    favorite: Boolean,
    onFavorite: () -> Unit,
    onSave: () -> Unit,
    onClose: () -> Unit,
) {
    val keyboard = LocalSoftwareKeyboardController.current
    LaunchedEffect(Unit) { keyboard?.hide() }
    var bars by remember { mutableStateOf(true) }
    BackHandler(onBack = onClose)
    Box(
        Modifier
            .fillMaxSize()
            .background(Palette.Background),
    ) {
        Zoomable(media, onTap = { bars = !bars }, onClose)
        if (bars) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .background(Palette.Scrim)
                    .statusBarsPadding()
                    .padding(horizontal = Sizes.Gap / 2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconButton(Icons.Close, "Close", onClose, color = Palette.TextBright)
                Line(
                    name,
                    Modifier
                        .weight(1f)
                        .padding(horizontal = Sizes.Gap),
                    style = LocalType.current.title,
                )
                IconButton(
                    if (favorite) Icons.Star else Icons.StarOutline,
                    if (favorite) "Remove from favorites" else "Add to favorites",
                    onFavorite,
                    color = Palette.TextBright,
                )
                IconButton(Icons.Download, "Save", onSave, color = Palette.TextBright)
            }
        }
    }
}

@Composable
private fun Zoomable(media: MediaRef, onTap: () -> Unit, onClose: () -> Unit) {
    var zoom by remember(media) { mutableFloatStateOf(1f) }
    var shift by remember(media) { mutableStateOf(Offset.Zero) }
    BoxWithConstraints(
        Modifier
            .fillMaxSize()
            .navigationBarsPadding(),
        contentAlignment = Alignment.Center,
    ) {
        val size = Offset(constraints.maxWidth.toFloat(), constraints.maxHeight.toFloat())
        fun limit(wanted: Offset): Offset {
            val room = size * ((zoom - 1f) / 2f)
            return Offset(wanted.x.coerceIn(-room.x, room.x), wanted.y.coerceIn(-room.y, room.y))
        }
        val gesture = rememberTransformableState { change, pan, _ ->
            zoom = (zoom * change).coerceIn(1f, MAX_ZOOM)
            shift = if (zoom > 1f) limit(shift + pan) else Offset(0f, shift.y + pan.y)
        }
        if (!gesture.isTransformInProgress && zoom == 1f && shift != Offset.Zero) {
            LaunchedEffect(Unit) {
                if (abs(shift.y) > size.y * CLOSE_AFTER) onClose() else shift = Offset.Zero
            }
        }
        val pictures = LocalPictures.current
        val pixels = constraints.maxWidth * DETAIL
        val picture = pictures?.get(media, false, pixels) ?: Picture.Loading
        LaunchedEffect(media, picture == Picture.Loading) {
            pictures?.load(media, false, pixels)
        }
        Box(
            Modifier
                .fillMaxSize()
                .pointerInput(media) {
                    detectTapGestures(
                        onTap = { onTap() },
                        onDoubleTap = {
                            zoom = if (zoom > 1f) 1f else TAP_ZOOM
                            shift = Offset.Zero
                        },
                    )
                }
                .transformable(gesture),
            contentAlignment = Alignment.Center,
        ) {
            when (picture) {
                Picture.Loading -> Dots()
                Picture.Failed -> Text("Couldn't load this picture.")
                is Picture.Ready -> {
                    val drawable = picture.drawable
                    val ratio = drawable.intrinsicWidth.toFloat() / drawable.intrinsicHeight
                    DrawnPicture(
                        picture,
                        Modifier
                            .graphicsLayer {
                                scaleX = zoom
                                scaleY = zoom
                                translationX = shift.x
                                translationY = shift.y
                            }
                            .aspectRatio(ratio),
                    )
                }
            }
        }
    }
}
