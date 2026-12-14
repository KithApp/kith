package dev.alessiodam.kith.picker

import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.Gif
import dev.alessiodam.kith.core.GifCommand
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.CheckRow
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet

@Composable
fun TagSheet(model: GifModel, gif: Gif, onClosed: () -> Unit) {
    val input = rememberTextFieldState()
    val library = model.library
    val names = library?.tags().orEmpty()
    val chosen = library?.favorite(gif.url)?.tags.orEmpty().mapNotNull { names.getOrNull(it.toInt()) }
    val typed = input.trimmed()
    Sheet(onClosed, title = "Tag GIF") {
        val create = {
            if (typed.isNotEmpty()) {
                if (names.any { it.equals(typed, ignoreCase = true) }) {
                    val known = names.first { it.equals(typed, ignoreCase = true) }
                    model.command(GifCommand.SetTag(known, listOf(gif), true))
                } else {
                    model.command(GifCommand.CreateTag(typed, listOf(gif)))
                }
                input.clearText()
            }
        }
        Field(input, "Find or create a tag", onDone = create) { Button("Add", create) }
        if (names.isEmpty()) {
            Note("No tags yet. Type a name to make the first one.")
        }
        names.filter { it.contains(typed, ignoreCase = true) }.forEach { name ->
            CheckRow(name, name in chosen, { on ->
                model.command(GifCommand.SetTag(name, listOf(gif), on))
            })
        }
    }
}

@Composable
fun TagGroup(state: AppState) {
    val library = state.gifs.library ?: return
    val names = library.tags()
    val counts = library.tagCounts()
    Group("Tags") {
        if (names.isEmpty()) {
            Note("No tags yet. Hold a GIF in the picker to tag it.")
            return@Group
        }
        Note("A hidden tag keeps its GIFs out of your favorites until you pick that tag.")
        names.forEachIndexed { index, name ->
            val hidden = library.isHidden(index.toUShort())
            val count = counts.tagged.getOrNull(index)?.toInt() ?: 0
            ListRow(
                name,
                detail = if (count == 1) "1 GIF" else "$count GIFs",
                color = if (hidden) Palette.Muted else Palette.Text,
            ) {
                IconButton(
                    if (hidden) Icons.EyeOff else Icons.Eye,
                    if (hidden) "Show $name" else "Hide $name",
                    { state.client.gifs(GifCommand.SetTagHidden(name, !hidden)) },
                )
                IconButton(Icons.Edit, "Rename $name", {
                    state.overlay = Overlay.Asked(
                        Form(
                            "Rename the tag",
                            "Its GIFs keep it under the new name.",
                            "Save",
                            listOf(Input("Tag name", given = name)),
                        ) { values, _ ->
                            state.client.gifs(GifCommand.RenameTag(name, values[0]))
                        },
                    )
                })
                IconButton(Icons.Delete, "Delete $name", {
                    state.overlay = Overlay.Confirm(
                        "Delete the tag $name?",
                        "Delete",
                        "The GIFs stay in your favorites.",
                        danger = true,
                    ) { state.client.gifs(GifCommand.DeleteTag(name)) }
                })
            }
        }
    }
}
