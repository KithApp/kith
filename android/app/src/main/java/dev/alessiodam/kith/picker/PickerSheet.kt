package dev.alessiodam.kith.picker

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import dev.alessiodam.kith.core.Emoji
import dev.alessiodam.kith.core.Gif
import dev.alessiodam.kith.core.Sticker
import dev.alessiodam.kith.core.toneSample
import dev.alessiodam.kith.packs.CopySource
import dev.alessiodam.kith.packs.sourceOf
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Choices
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Sheet

private const val HEIGHT = 0.78f
private const val SHORT_HEIGHT = 1f
private const val SHORT_WINDOW = 480
private const val TONES = 6

enum class PickerTab(val label: String, val hint: String) {
    Emoji("Emoji", "Search emoji"),
    Gifs("GIFs", "Search GIFs"),
    Stickers("Stickers", "Search stickers"),
}

class PickerTarget(
    val emoji: (Emoji) -> Unit,
    val gif: ((Gif, GifView) -> Unit)? = null,
    val sticker: ((Sticker) -> Unit)? = null,
)

@Composable
fun PickerSheet(
    emoji: EmojiModel,
    gifs: GifModel,
    target: PickerTarget,
    onCopy: (CopySource) -> Unit,
    onClosed: () -> Unit,
) {
    var tab by rememberSaveable { mutableStateOf(PickerTab.Emoji) }
    var gifView by rememberSaveable { mutableStateOf(GifView.Favorites) }
    var tones by remember { mutableStateOf(false) }
    var held by remember { mutableStateOf<Emoji?>(null) }
    var heldGif by remember { mutableStateOf<Gif?>(null) }
    var tagged by remember { mutableStateOf<Gif?>(null) }
    val search = rememberTextFieldState()
    val query = search.text.toString()
    LaunchedEffect(Unit) { emoji.ensurePacks() }
    val short = LocalConfiguration.current.screenHeightDp < SHORT_WINDOW
    Sheet(onClosed, scrolls = false) { sheet ->
        Column(
            Modifier.fillMaxHeight(if (short) SHORT_HEIGHT else HEIGHT),
            verticalArrangement = Arrangement.spacedBy(Sizes.Gap / 2),
        ) {
            if (target.gif != null) {
                Choices(PickerTab.entries.map { it.label }, tab.ordinal) {
                    tab = PickerTab.entries[it]
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Field(
                    search,
                    if (tab == PickerTab.Gifs) gifView.hint else tab.hint,
                    Modifier.weight(1f),
                    keyboard = Keyboards.Search,
                    icon = Icons.Search,
                )
                if (tab == PickerTab.Emoji) {
                    IconButton(Icons.Account, "Skin tone", { tones = !tones }, selected = tones)
                }
            }
            if (tones && tab == PickerTab.Emoji) {
                ToneRow {
                    emoji.setTone(it)
                    tones = false
                }
            }
            Box(
                Modifier
                    .weight(1f)
                    .fillMaxWidth(),
            ) {
                when (tab) {
                    PickerTab.Emoji -> EmojiGrid(
                        emoji,
                        query,
                        { picked ->
                            emoji.used(picked)
                            target.emoji(picked)
                            if (target.gif == null) {
                                sheet.close {}
                            }
                        },
                        { held = it },
                    )
                    PickerTab.Gifs -> GifGrid(
                        gifs,
                        gifView,
                        { gifView = it },
                        query,
                        search::setTextAndPlaceCursorAtEnd,
                        { gif -> sheet.close { target.gif?.invoke(gif, gifView) } },
                        { heldGif = it },
                    )
                    PickerTab.Stickers -> StickerGrid(
                        emoji,
                        query,
                        { sticker -> sheet.close { target.sticker?.invoke(sticker) } },
                        { held = it.emoji },
                    )
                }
            }
        }
    }
    held?.let { EmojiMenu(emoji, it, onCopy) { held = null } }
    heldGif?.let { gif ->
        GifMenu(gifs, gif, {
            tagged = gif
            heldGif = null
        }) { heldGif = null }
    }
    tagged?.let { TagSheet(gifs, it) { tagged = null } }
}

@Composable
private fun ToneRow(onPick: (UByte) -> Unit) {
    val samples = remember { List(TONES) { toneSample(it.toUByte()) } }
    Row(Modifier.fillMaxWidth()) {
        samples.forEachIndexed { tone, sample ->
            Box(Modifier.weight(1f)) {
                EmojiCell(sample, Sizes.AvatarList, { onPick(tone.toUByte()) })
            }
        }
    }
}

@Composable
private fun EmojiMenu(
    model: EmojiModel,
    emoji: Emoji,
    onCopy: (CopySource) -> Unit,
    onClosed: () -> Unit,
) {
    val favorite = model.isFavorite(emoji)
    Sheet(onClosed, title = emoji.shortcode?.let { ":${it.trim(':')}:" } ?: emoji.key) { sheet ->
        MenuRow(
            if (favorite) Icons.Star else Icons.StarOutline,
            if (favorite) "Remove from favorites" else "Add to favorites",
            { sheet.close { model.setFavorite(emoji, !favorite) } },
        )
        if (emoji.media != null) {
            MenuRow(Icons.Copy, "Copy to pack", {
                sheet.close {
                    onCopy(model.sticker(emoji.key)?.let(::sourceOf) ?: sourceOf(emoji))
                }
            }, opens = true)
        }
    }
}

@Composable
private fun GifMenu(model: GifModel, gif: Gif, onTag: () -> Unit, onClosed: () -> Unit) {
    val favorite = model.isFavorite(gif.url)
    Sheet(onClosed) { sheet ->
        MenuRow(
            if (favorite) Icons.Star else Icons.StarOutline,
            if (favorite) "Remove from favorites" else "Add to favorites",
            { sheet.close { model.setFavorite(gif, !favorite) } },
        )
        if (favorite) {
            MenuRow(Icons.Flag, "Tags", onTag, opens = true)
        }
    }
}
