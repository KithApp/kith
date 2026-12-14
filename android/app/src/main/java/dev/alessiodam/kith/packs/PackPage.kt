package dev.alessiodam.kith.packs

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.compose.copyForUpload
import dev.alessiodam.kith.core.EmojiCommand
import dev.alessiodam.kith.core.ManagedPack
import dev.alessiodam.kith.core.PackEdit
import dev.alessiodam.kith.core.PackEntry
import dev.alessiodam.kith.core.PackRef
import dev.alessiodam.kith.core.PackUsage
import dev.alessiodam.kith.picker.EmojiCell
import dev.alessiodam.kith.settings.ActionRow
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.settings.rememberPicturePicker
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Shapes
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Choices
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SwitchRow

private val Cell = 56.dp
private val Usages = listOf(
    PackUsage.EMOTICON to "Emoji",
    PackUsage.STICKER to "Stickers",
    PackUsage.BOTH to "Both",
)

@Composable
fun PackPage(state: AppState, pack: ManagedPack, back: () -> Unit) {
    val model = state.packs
    val ref = pack.pack
    var marked by remember(ref) { mutableStateOf(emptySet<String>()) }
    var chosen by remember(ref) { mutableStateOf<PackEntry?>(null) }
    var copying by remember(ref) { mutableStateOf(false) }
    val selected = marked.filter { code -> pack.entries.any { it.shortcode == code } }
    SettingsPage(packName(pack), place(pack), back) {
        if (ref != PackRef.Personal) {
            SwitchRow("Use in every room", pack.enabledGlobally, {
                state.client.emoji(EmojiCommand.EnablePack(ref, it))
            })
        }
        if (pack.editable) {
            PackActions(state, pack, back)
        }
        model.progress?.let { Note(it) }
        Group("${pack.entries.size} emoji") {
            if (selected.isEmpty()) {
                Note(
                    when {
                        pack.entries.isEmpty() -> "No emoji yet."
                        pack.editable -> "Tap an emoji to edit it. Hold to pick several."
                        else -> "You can't edit this pack. Tap the ones you want to copy."
                    },
                )
            } else {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(vertical = Sizes.Gap),
                    horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
                ) {
                    Button("Clear ${selected.size}", { marked = emptySet() }, kind = ButtonKind.Quiet)
                    Button("Copy", { copying = true })
                    if (pack.editable) {
                        Button("Delete", {
                            model.edit(ref, PackEdit.Remove(selected))
                            marked = emptySet()
                        }, kind = ButtonKind.Danger)
                    }
                }
            }
            val toggle = { code: String ->
                marked = if (code in marked) marked - code else marked + code
            }
            FlowRow {
                pack.entries.forEach { entry ->
                    val code = entry.shortcode
                    Box(
                        Modifier
                            .size(Cell)
                            .clip(Shapes.Small)
                            .background(if (code in marked) Palette.Selected else Palette.Background),
                    ) {
                        EmojiCell(entry.emoji, Cell, {
                            if (marked.isEmpty() && pack.editable) chosen = entry else toggle(code)
                        }, { toggle(code) })
                    }
                }
            }
        }
    }
    chosen?.let { EntrySheet(state, pack, it) { chosen = null } }
    if (copying) {
        CopySheet(state, ref, selected, pack.editable) {
            copying = false
            marked = emptySet()
        }
    }
}

@Composable
private fun PackActions(state: AppState, pack: ManagedPack, back: () -> Unit) {
    val model = state.packs
    val context = LocalContext.current
    val ref = pack.pack
    val images = rememberLauncherForActivityResult(OpenMultipleDocuments()) { found ->
        if (found.isNotEmpty()) {
            state.launch { model.upload(pack, found.mapNotNull { copyForUpload(context, it) }) }
        }
    }
    val picture = rememberPicturePicker(state) { model.edit(ref, PackEdit.SetAvatar(it)) }
    ActionRow("Add images", "The shortcode comes from the file name.", "Add", {
        images.launch(arrayOf("image/*"))
    }, primary = true)
    ActionRow("Name", packName(pack), "Rename", {
        state.overlay = Overlay.Asked(
            Form(
                "Rename the pack",
                "People see it in the emoji picker.",
                "Save",
                listOf(Input("Pack name", given = pack.name.orEmpty())),
            ) { values, _ -> model.edit(ref, PackEdit.Rename(values[0])) },
        )
    })
    ActionRow("Picture", "Shown next to the name of the pack.", "Change", picture)
    Group("Use as") {
        Choices(Usages.map { it.second }, Usages.indexOfFirst { it.first == pack.usage }) {
            model.edit(ref, PackEdit.SetUsage(Usages[it].first))
        }
    }
    if (ref != PackRef.Personal) {
        ActionRow("Delete pack", "All its emoji are gone for everyone.", "Delete", {
            state.overlay = Overlay.Confirm(
                "Delete this pack?",
                "Delete",
                "Delete this pack and all its emoji for everyone?",
                danger = true,
            ) {
                model.edit(ref, PackEdit.Delete)
                back()
            }
        }, danger = true)
    }
}
