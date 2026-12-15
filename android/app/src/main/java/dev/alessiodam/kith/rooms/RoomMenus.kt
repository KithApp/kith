package dev.alessiodam.kith.rooms

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.calls.joinCall
import dev.alessiodam.kith.calls.rememberMicrophone
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.core.NotificationCommand
import dev.alessiodam.kith.core.NotificationMode
import dev.alessiodam.kith.core.Place
import dev.alessiodam.kith.core.ReportTarget
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.RoomPlace
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.spaces.CreateTarget
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Ask
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.Page
import dev.alessiodam.kith.theme.Icon
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.Separator
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.SheetScope

private const val HOUR_MS = 3_600_000L

@Composable
private fun Divider() = Separator(Modifier.padding(vertical = Sizes.Gap / 2))

@Composable
fun RoomMenu(state: AppState, row: RoomRow, onClosed: () -> Unit) {
    val client = state.client
    val id = row.id
    val space = state.rooms.view.space
    val summary = state.rooms.room(id)
    val withMicrophone = rememberMicrophone(state)
    Sheet(onClosed, title = row.name) { sheet ->
        if (row.unread || row.mentions > 0) {
            MenuRow(Icons.CheckAll, "Mark as read", {
                sheet.close {
                    client.changeMembership(MembershipChange.MarkRead(listOf(id)))
                    row.directUser?.let(state.transfers::seenFrom)
                }
            })
        } else if (row.joined) {
            MenuRow(Icons.Message, "Mark as unread", {
                sheet.close { client.room(RoomCommand.SetMarkedUnread(id, true)) }
            })
        }
        if (row.joined) {
            MenuRow(Icons.Phone, "Join voice", {
                withMicrophone { state.joinCall(id) }
                sheet.close {}
            })
        }
        MenuRow(Icons.Link, "Copy link", {
            sheet.close { client.room(RoomCommand.MakeLink(id, null)) }
        })
        if (row.joined) {
            val place = summary?.place ?: RoomPlace.NORMAL
            PlaceRow(sheet, Icons.StarOutline, "favorites", RoomPlace.FAVOURITE, place) {
                client.room(RoomCommand.SetPlace(id, it))
            }
            PlaceRow(sheet, Icons.ArrowDown, "low priority", RoomPlace.LOW_PRIORITY, place) {
                client.room(RoomCommand.SetPlace(id, it))
            }
            MenuRow(Icons.BellOutline, "Notifications", {
                sheet.step { state.overlay = Overlay.Notify(id, row.name, false) }
            }, opens = true)
        }
        if (space != null || row.joined && !row.direct) {
            Divider()
            MenuRow(Icons.AccountPlus, "Invite people", {
                sheet.close { state.page = Page.Invite(id) }
            })
            MenuRow(Icons.Settings, "Room settings", {
                sheet.close { state.page = Page.RoomSettings(id) }
            })
        }
        if (space != null) {
            MoveRows(state, sheet, space, id)
            MenuRow(Icons.Delete, "Delete room", {
                sheet.close { state.overlay = Overlay.Delete(space, id, row.name, false) }
            }, danger = true)
        }
        if (row.joined) {
            Divider()
            MenuRow(Icons.Flag, "Report room", {
                sheet.step {
                    val ask = Ask.Report(ReportTarget.Room(id), row.name)
                    state.overlay = Overlay.Reason(ask)
                }
            }, danger = true)
            if (summary?.serverNotices != true) {
                MenuRow(
                    Icons.DoorOpen,
                    if (row.direct) "Close conversation" else "Leave room",
                    { sheet.close { state.overlay = Overlay.Leave(id, row.name, row.direct) } },
                    danger = true,
                )
            }
        }
    }
}

@Composable
private fun MoveRows(state: AppState, sheet: SheetScope, space: String, id: String) {
    val move = { place: Place ->
        sheet.close { state.client.server(ServerCommand.MoveChannel(space, id, place)) }
    }
    MenuRow(Icons.ChevronUp, "Move up", { move(Place.Up) })
    MenuRow(Icons.ChevronDown, "Move down", { move(Place.Down) })
    MenuRow(Icons.FolderMove, "Move to category", {
        sheet.step { state.overlay = Overlay.MoveTo(space, id) }
    }, opens = true)
}

@Composable
private fun PlaceRow(
    sheet: SheetScope,
    icon: Icon,
    name: String,
    place: RoomPlace,
    current: RoomPlace,
    onPlace: (RoomPlace) -> Unit,
) {
    val there = current == place
    MenuRow(
        icon,
        if (there) "Remove from $name" else "Add to $name",
        { sheet.close { onPlace(if (there) RoomPlace.NORMAL else place) } },
    )
}

@Composable
fun SpaceMenu(state: AppState, id: String, onClosed: () -> Unit) {
    val name = state.rooms.spaces.firstOrNull { it.id == id }?.name.orEmpty()
    val hidden = state.preferences.now.hideMutedRooms
    Sheet(onClosed, title = name) { sheet ->
        MenuRow(Icons.AccountPlus, "Invite people", {
            sheet.close { state.page = Page.Invite(id) }
        })
        MenuRow(Icons.CheckAll, "Mark as read", {
            sheet.close { state.client.changeMembership(MembershipChange.MarkSpaceRead(id)) }
        })
        MenuRow(Icons.BellOutline, "Notifications", {
            sheet.step { state.overlay = Overlay.Notify(id, name, true) }
        }, opens = true)
        MenuRow(Icons.AccountEdit, "Your profile here", {
            sheet.step { state.overlay = Overlay.SpaceProfile(id, name) }
        })
        MenuRow(Icons.Settings, "Space settings", {
            sheet.close { state.page = Page.RoomSettings(id) }
        })
        Divider()
        MenuRow(Icons.Add, "Create room", {
            val target = CreateTarget(id, null, ChannelKind.ROOM)
            sheet.step { state.overlay = Overlay.Create(target) }
        })
        MenuRow(Icons.FolderPlus, "Create category", {
            val target = CreateTarget(id, null, ChannelKind.CATEGORY)
            sheet.step { state.overlay = Overlay.Create(target) }
        })
        MenuRow(
            if (hidden) Icons.Eye else Icons.EyeOff,
            if (hidden) "Show muted rooms" else "Hide muted rooms",
            {
                sheet.close {
                    state.preferences.change { it.copy(hideMutedRooms = !hidden) }
                    state.rooms.refresh()
                }
            },
        )
        Divider()
        MenuRow(Icons.DoorOpen, "Leave space", {
            sheet.close { state.overlay = Overlay.LeaveSpace(id, name) }
        }, danger = true)
    }
}

@Composable
fun CategoryMenu(state: AppState, row: SidebarRow.Category, onClosed: () -> Unit) {
    val space = state.rooms.view.space ?: return
    Sheet(onClosed, title = row.name) { sheet ->
        MenuRow(Icons.Add, "Create room", {
            val target = CreateTarget(space, row.id, ChannelKind.ROOM)
            sheet.step { state.overlay = Overlay.Create(target) }
        })
        MenuRow(Icons.FolderPlus, "Create category inside", {
            val target = CreateTarget(space, row.id, ChannelKind.CATEGORY)
            sheet.step { state.overlay = Overlay.Create(target) }
        })
        MenuRow(Icons.Settings, "Category settings", {
            sheet.close { state.page = Page.RoomSettings(row.id) }
        })
        MoveRows(state, sheet, space, row.id)
        Divider()
        MenuRow(Icons.Delete, "Delete category", {
            sheet.close { state.overlay = Overlay.Delete(space, row.id, row.name, true) }
        }, danger = true)
    }
}

@Composable
fun MoveSheet(state: AppState, move: Overlay.MoveTo, onClosed: () -> Unit) {
    val categories = state.rooms.channelsOf(move.spaceId)
        .filter { it.kind == ChannelKind.CATEGORY && it.id != move.id }
    Sheet(onClosed, title = "Move to category") { sheet ->
        (listOf(move.spaceId to "No category") + categories.map { it.id to it.name })
            .forEach { (id, name) ->
                MenuRow(Icons.FolderMove, name, {
                    sheet.close {
                        val command =
                            ServerCommand.MoveChannel(move.spaceId, move.id, Place.Into(id))
                        state.client.server(command)
                    }
                })
            }
    }
}

fun modeLabel(mode: NotificationMode) = when (mode) {
    NotificationMode.ALL_MESSAGES -> "All messages"
    NotificationMode.MENTIONS_AND_KEYWORDS -> "Mentions only"
    NotificationMode.MUTE -> "Nothing"
}

@Composable
fun NotifySheet(state: AppState, shown: Overlay.Notify, onClosed: () -> Unit) {
    val rules = state.rules
    val id = shown.id
    val client = state.client
    Sheet(onClosed, title = shown.name) { sheet ->
        Note("Notifications")
        val mode = if (shown.space) rules?.spaces?.get(id) else rules?.rooms?.get(id)
        val set = { choice: NotificationMode? ->
            client.notifications(
                if (shown.space) {
                    NotificationCommand.SetSpace(id, choice)
                } else {
                    NotificationCommand.SetRooms(listOf(id), choice)
                },
            )
        }
        NotificationMode.entries.forEach { choice ->
            RadioRow(modeLabel(choice), mode == choice, { set(choice) })
        }
        RadioRow("Use default", mode == null, { set(null) })
        Divider()
        if (rules?.mutedUntil?.containsKey(id) == true) {
            MenuRow(Icons.BellRing, "Turn back on", {
                sheet.close { client.notifications(NotificationCommand.Unmute(id)) }
            }, detail = rules.mutedUntil[id]?.let { "Muted until ${state.clock.moment(it)}" })
        } else {
            MenuRow(Icons.BellOff, "Mute for 1 hour", {
                val until = (System.currentTimeMillis() + HOUR_MS).toULong()
                sheet.close { client.notifications(NotificationCommand.Mute(id, until)) }
            })
            MenuRow(Icons.BellOff, "Mute until I turn it on", {
                sheet.close { client.notifications(NotificationCommand.Mute(id, null)) }
            })
        }
    }
}

@Composable
fun AddMenu(state: AppState, onClosed: () -> Unit) {
    Sheet(onClosed) { sheet ->
        MenuRow(
            Icons.Add,
            "Create a space",
            { sheet.step { state.overlay = Overlay.Create(null) } },
            detail = "Your own group of rooms, with roles and invites.",
        )
        MenuRow(
            Icons.Compass,
            "Explore public spaces",
            { sheet.close { state.page = Page.Explore } },
            detail = "Browse public rooms and spaces on your homeserver or another one.",
        )
        MenuRow(
            Icons.LogIn,
            "Join with an address",
            { sheet.close { state.page = Page.Find } },
            detail = "Join a space or room, or message someone.",
        )
    }
}
