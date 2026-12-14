package dev.alessiodam.kith.manage

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.Channel
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.Place
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.ServerAccess
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.settings.ActionRow
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.spaces.CreateTarget
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.Page
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SwitchRow

private const val DEEPEST_INDENT = 3
private val Indent = 12.dp

@Composable
fun AddressesPage(state: AppState, model: ManageModel, back: () -> Unit) {
    val input = rememberTextFieldState()
    val what = if (model.space) "space" else "room"
    val client = state.client
    SettingsPage(
        "Addresses",
        "People use an address like #general:example.org to find this $what.",
        back,
    ) {
        val addresses = model.addresses
        if (addresses == null) {
            Note("Loading the addresses.")
            return@SettingsPage
        }
        val editable = addresses.canEdit
        val others = addresses.other.filter { it != addresses.main }
        if (addresses.main == null && others.isEmpty()) {
            Note("No address yet. Without one, people join by invite or link.")
        }
        val remove = { address: String ->
            client.room(RoomCommand.RemoveAddress(model.id, address))
        }
        addresses.main?.let { main ->
            ListRow(main, detail = "Main address") {
                if (editable) {
                    IconButton(Icons.Close, "Remove $main", { remove(main) })
                }
            }
        }
        others.forEach { address ->
            ListRow(address) {
                if (editable) {
                    Button("Make main", {
                        client.room(RoomCommand.SetMainAddress(model.id, address))
                    }, kind = ButtonKind.Quiet)
                    IconButton(Icons.Close, "Remove $address", { remove(address) })
                }
            }
        }
        if (editable) {
            val add = {
                val name = input.trimmed().trimStart('#').substringBefore(':')
                if (name.isNotEmpty()) {
                    client.room(RoomCommand.AddAddress(model.id, name))
                    input.clearText()
                }
            }
            Group("Add an address") {
                Field(input, "general", keyboard = Keyboards.Url, onDone = add) {
                    Button("Add", add)
                }
            }
        }
        Group("Directory") {
            SwitchRow(
                "Show in the room directory of your homeserver",
                addresses.listed,
                { client.room(RoomCommand.SetListed(model.id, it)) },
                enabled = editable,
            )
        }
    }
}

@Composable
fun HomeserversPage(state: AppState, model: ManageModel, back: () -> Unit) {
    val input = rememberTextFieldState()
    val what = if (model.space) "space" else "room"
    val editable = model.settings?.canEdit == true
    val own = state.rooms.view.own?.userId.orEmpty().substringAfter(':')
    SettingsPage("Homeservers", "Which homeservers can take part in this $what.", back) {
        val access = model.access
        if (access == null) {
            Note("Loading the list.")
            return@SettingsPage
        }
        val save = { next: ServerAccess ->
            state.client.room(RoomCommand.SetServerAccess(model.id, next))
        }
        Servers("Blocked homeservers", access.denied, "No homeserver is blocked.", { editable }) {
            save(access.without(it, false))
        }
        Servers(
            "Allowed homeservers",
            if (access.forEveryone()) emptyList() else access.allowed,
            "Every homeserver that is not blocked.",
            { editable && (it != own || access.allowed.size == 1) },
        ) { save(access.without(it, true)) }
        if (editable) {
            val add = { allow: Boolean ->
                val next = access.with(input.trimmed(), allow, own)
                if (next == null) {
                    state.toasts.error("Enter a homeserver, like example.org or *.example.org.")
                } else {
                    save(next)
                    input.clearText()
                }
            }
            Group("Add a homeserver") {
                Field(input, "example.org or *.example.org", keyboard = Keyboards.Url)
                ActionRow("Block it", "It can't take part here.", "Block", { add(false) })
                ActionRow(
                    "Allow only listed homeservers",
                    "Everyone else is shut out. Your own homeserver stays on the list.",
                    "Allow only",
                    { add(true) },
                )
            }
        }
        Group("More") {
            SwitchRow(
                "Allow homeservers that only have an IP address",
                access.allowIpAddresses,
                { save(access.copy(allowIpAddresses = it)) },
                enabled = editable,
            )
        }
    }
}

@Composable
private fun Servers(
    title: String,
    servers: List<String>,
    empty: String,
    removable: (String) -> Boolean,
    onRemove: (String) -> Unit,
) = Group(title) {
    if (servers.isEmpty()) {
        Note(empty)
    }
    servers.forEach { server ->
        ListRow(server) {
            if (removable(server)) {
                IconButton(Icons.Close, "Remove $server", { onRemove(server) })
            }
        }
    }
}

@Composable
fun RoomsPage(state: AppState, model: ManageModel, back: () -> Unit) {
    val manage = model.settings?.canManageChannels == true
    val view = state.rooms.view
    val channels = remember(view, model.id) { state.rooms.channelsOf(model.id) }
    SettingsPage(
        "Rooms",
        "The rooms and categories people see in the sidebar, in this order.",
        back,
    ) {
        if (manage) {
            val create = { kind: ChannelKind ->
                state.overlay = Overlay.Create(CreateTarget(model.id, null, kind))
            }
            ActionRow("Room", "A place to write or call.", "Create", { create(ChannelKind.ROOM) })
            ActionRow("Category", "Groups rooms in the sidebar.", "Create", {
                create(ChannelKind.CATEGORY)
            })
        }
        Group("In this order") {
            if (channels.isEmpty()) {
                Note("No rooms here yet.")
            }
            channels.forEach { ChannelRow(state, model, it, manage) }
        }
    }
}

@Composable
private fun ChannelRow(state: AppState, model: ManageModel, channel: Channel, manage: Boolean) {
    val category = channel.kind == ChannelKind.CATEGORY
    val move = { place: Place ->
        state.client.server(ServerCommand.MoveChannel(model.id, channel.id, place))
    }
    ListRow(
        channel.name,
        Modifier.padding(
            start = Indent * channel.depth.toInt().coerceAtMost(DEEPEST_INDENT),
        ),
        color = if (category) Palette.TextSecondary else Palette.Text,
        onClick = { state.page = Page.RoomSettings(channel.id, Page.RoomSettings(model.id)) },
        leading = {
            Glyph(
                when {
                    category -> Icons.ChevronDown
                    channel.isVoice -> Icons.Volume
                    else -> Icons.Channel
                },
                color = Palette.Muted,
            )
        },
    ) {
        if (manage) {
            IconButton(Icons.ChevronUp, "Move ${channel.name} up", { move(Place.Up) })
            IconButton(Icons.ChevronDown, "Move ${channel.name} down", { move(Place.Down) })
            IconButton(Icons.Delete, "Remove ${channel.name} from the space", {
                state.overlay = Overlay.Delete(model.id, channel.id, channel.name, category)
            })
        }
    }
}
