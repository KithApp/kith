package dev.alessiodam.kith.packs

import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.core.EmojiCommand
import dev.alessiodam.kith.core.ManagedPack
import dev.alessiodam.kith.core.PackRef
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.SlidingPane

fun packName(pack: ManagedPack) = pack.name ?: when (pack.pack) {
    PackRef.Personal -> "Your emoji"
    is PackRef.Room -> "Emoji pack"
}

fun place(pack: ManagedPack) = when {
    pack.pack == PackRef.Personal -> "Your personal pack, in every room"
    pack.enabledGlobally -> "In ${pack.roomName}, turned on for you everywhere"
    else -> "In ${pack.roomName}"
}

@Composable
fun PacksPage(state: AppState, roomId: String?, back: () -> Unit) {
    val model = state.packs
    var open by remember { mutableStateOf<PackRef?>(null) }
    var last by remember { mutableStateOf<PackRef?>(null) }
    open?.let { last = it }
    LaunchedEffect(roomId) { model.load(roomId) }
    val close = { open = null }
    SlidingPane(
        open != null,
        close,
        below = { PackList(state, roomId, back) { open = it } },
    ) {
        val pack = model.library?.packs?.firstOrNull { it.pack == last }
        if (pack == null) {
            SettingsPage("Emoji pack", null, close) { Note("This pack is gone.") }
        } else {
            PackPage(state, pack, close)
        }
    }
}

@Composable
private fun PackList(
    state: AppState,
    roomId: String?,
    back: () -> Unit,
    onOpen: (PackRef) -> Unit,
) {
    var creating by remember { mutableStateOf(false) }
    SettingsPage(
        "Emoji",
        if (roomId == null) {
            "Your emoji and stickers, and the packs of your rooms and spaces."
        } else {
            "Emoji packs here. Everyone here can use them."
        },
        back,
    ) {
        val library = state.packs.library
        if (library == null) {
            Note("Loading emoji packs")
            return@SettingsPage
        }
        if (library.packs.isEmpty()) {
            Note("No emoji packs here yet.")
        }
        library.packs.forEach { pack ->
            ListRow(
                packName(pack),
                detail = "${pack.entries.size} emoji\n${place(pack)}",
                onClick = { onOpen(pack.pack) },
                leading = { PackPicture(pack) },
            )
        }
        if (library.rooms.isNotEmpty()) {
            Group("New pack") {
                Note("A pack lives in a room or space. Everyone there can use its emoji, and people can turn it on for every room.")
                Button("New pack", { creating = true })
            }
        }
    }
    if (creating) {
        val rooms = state.packs.library?.rooms.orEmpty()
        val ask = { id: String ->
            state.overlay = Overlay.Asked(
                Form(
                    "New emoji pack",
                    "It goes into ${rooms.firstOrNull { it.roomId == id }?.name}.",
                    "Create",
                    listOf(Input("Pack name")),
                ) { values, _ ->
                    state.client.emoji(EmojiCommand.CreatePack(id, values[0], null))
                },
            )
        }
        if (rooms.size == 1) {
            LaunchedEffect(Unit) {
                creating = false
                ask(rooms[0].roomId)
            }
        } else {
            Sheet({ creating = false }, title = "Where does the pack go?") { sheet ->
                rooms.forEach { room ->
                    MenuRow(Icons.Channel, room.name, { sheet.close { ask(room.roomId) } })
                }
            }
        }
    }
}

@Composable
fun PackPicture(pack: ManagedPack) = Avatar(
    packName(pack),
    pack.avatar ?: pack.entries.firstOrNull()?.emoji?.media,
    Sizes.AvatarTimeline,
)
