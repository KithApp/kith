package dev.alessiodam.kith.members

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import dev.alessiodam.kith.chat.DrawnPicture
import dev.alessiodam.kith.chat.Filling
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.state.LocalPictures
import dev.alessiodam.kith.state.Picture
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes

private const val RATIO = 3f

@Composable
fun Banner(media: MediaRef, modifier: Modifier = Modifier, shape: Shape = Shapes.Panel) {
    val pictures = LocalPictures.current
    BoxWithConstraints(
        modifier
            .fillMaxWidth()
            .aspectRatio(RATIO)
            .clip(shape)
            .background(Palette.Field),
    ) {
        val pixels = constraints.maxWidth
        val picture = pictures?.get(media, true, pixels) ?: Picture.Loading
        if (picture == Picture.Loading) {
            LaunchedEffect(media, pixels) { pictures?.load(media, true, pixels) }
        }
        (picture as? Picture.Ready)?.let { DrawnPicture(it, filling = Filling.Covering, still = true) }
    }
}
