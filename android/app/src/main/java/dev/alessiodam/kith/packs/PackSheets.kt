package dev.alessiodam.kith.packs

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.core.EmojiCommand
import dev.alessiodam.kith.core.ManagedPack
import dev.alessiodam.kith.core.PackEdit
import dev.alessiodam.kith.core.PackEntry
import dev.alessiodam.kith.core.PackRef
import dev.alessiodam.kith.core.shortcodeProblem
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.settings.rememberPicturePicker
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun EntrySheet(
    state: AppState,
    pack: ManagedPack,
    entry: PackEntry,
    onClosed: () -> Unit,
) {
    val model = state.packs
    val ref = pack.pack
    val code = entry.shortcode
    var copying by remember { mutableStateOf(false) }
    val replace = rememberPicturePicker(state) {
        model.edit(ref, PackEdit.ReplaceImage(code, it))
        onClosed()
    }
    if (copying) {
        CopySheet(state, ref, listOf(code), pack.editable, onClosed)
        return
    }
    Sheet(onClosed, title = ":$code:") { sheet ->
        MenuRow(Icons.Edit, "Change the shortcode", {
            sheet.close {
                state.overlay = Overlay.Asked(
                    Form(
                        "Change the shortcode",
                        "Lowercase letters, digits, _, - and +.",
                        "Save",
                        listOf(Input("Shortcode", given = code)),
                    ) { values, _ -> rename(state, pack, code, values[0].trim(':')) },
                )
            }
        })
        MenuRow(Icons.Quote, "Change the description", {
            sheet.close {
                state.overlay = Overlay.Asked(
                    Form(
                        "Describe :$code:",
                        "Search finds it by these words too.",
                        "Save",
                        listOf(Input("Description", given = entry.image.body.orEmpty())),
                    ) { values, _ -> model.edit(ref, PackEdit.SetBody(code, values[0])) },
                )
            }
        })
        MenuRow(Icons.Image, "Replace image", replace)
        MenuRow(Icons.Copy, "Copy to another pack", { copying = true }, opens = true)
        MenuRow(Icons.Delete, "Delete", {
            sheet.close { model.edit(ref, PackEdit.Remove(listOf(code))) }
        }, danger = true)
    }
}

private fun rename(state: AppState, pack: ManagedPack, from: String, to: String) {
    if (from == to) {
        return
    }
    val taken = pack.entries.any { it.shortcode == to }
    val problem = problemText(shortcodeProblem(to, taken), to)
    if (problem == null) {
        state.packs.edit(pack.pack, PackEdit.RenameEmoji(from, to))
    } else {
        state.toasts.error(problem)
    }
}

@Composable
fun CopySheet(
    state: AppState,
    from: PackRef,
    codes: List<String>,
    movable: Boolean,
    onClosed: () -> Unit,
) {
    var move by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        if (state.packs.library == null) {
            state.packs.load(null)
        }
    }
    val packs = state.packs.library?.packs.orEmpty().filter { it.editable && it.pack != from }
    Sheet(onClosed, title = if (move) "Move to" else "Copy to") { sheet ->
        if (movable) {
            SwitchRow("Take them out of this pack", move, { move = it })
        }
        if (packs.isEmpty()) {
            Note("You can edit no other pack here.")
        }
        packs.forEach { pack ->
            ListRow(packName(pack), detail = place(pack), onClick = {
                sheet.close {
                    state.client.emoji(EmojiCommand.CopyEmoji(from, pack.pack, codes, !move))
                }
            }, leading = { PackPicture(pack) })
        }
    }
}
