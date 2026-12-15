import KithCore
import SwiftUI

struct MenuDivider: View {
    var body: some View { Separator().padding(.vertical, Sizes.gap / 2) }
}

struct RoomMenu: View {
    let state: AppState
    let row: RoomRow
    let onClosed: () -> Void

    var body: some View {
        let client = state.client
        let id = row.id
        let space = state.rooms.view.space
        let summary = state.rooms.room(id)
        Sheet(title: row.name, onClosed: onClosed) { sheet in
            if row.unread || row.mentions > 0 {
                MenuRow(Icons.checkAll, "Mark as read") {
                    sheet.close { client.changeMembership(change: .markRead(value: [id])) }
                }
            } else if row.joined {
                MenuRow(Icons.message, "Mark as unread") {
                    sheet.close { client.room(command: .setMarkedUnread(roomId: id, unread: true)) }
                }
            }
            if row.joined {
                MenuRow(Icons.phone, "Join voice") {
                    state.withMicrophone { client.joinCall(roomId: id) }
                    sheet.close()
                }
            }
            MenuRow(Icons.link, "Copy link") {
                sheet.close { client.room(command: .makeLink(roomId: id, eventId: nil)) }
            }
            if row.joined {
                let place = summary?.place ?? .normal
                let setPlace = { (next: RoomPlace) in client.room(command: .setPlace(roomId: id, place: next)) }
                PlaceRow(sheet: sheet, icon: Icons.starOutline, name: "favorites", place: .favourite, current: place, onPlace: setPlace)
                PlaceRow(sheet: sheet, icon: Icons.arrowDown, name: "low priority", place: .lowPriority, current: place, onPlace: setPlace)
                MenuRow(Icons.bellOutline, "Notifications", opens: true) {
                    sheet.close { state.show(.notify(id: id, name: row.name, space: false)) }
                }
            }
            if space != nil || row.joined && !row.direct {
                MenuDivider()
                MenuRow(Icons.accountPlus, "Invite people") {
                    sheet.close { state.page = .invite(id: id) }
                }
                MenuRow(Icons.settings, "Room settings") {
                    sheet.close { state.page = .roomSettings(id: id) }
                }
            }
            if let space {
                MoveRows(state: state, sheet: sheet, space: space, id: id)
                MenuRow(Icons.delete, "Delete room", danger: true) {
                    sheet.close { state.show(.delete(spaceId: space, id: id, name: row.name, category: false)) }
                }
            }
            if row.joined {
                MenuDivider()
                MenuRow(Icons.flag, "Report room", danger: true) {
                    sheet.close { state.show(.reason(.report(.room(value: id), name: row.name))) }
                }
                if summary?.serverNotices != true {
                    MenuRow(Icons.doorOpen, row.direct ? "Close conversation" : "Leave room", danger: true) {
                        sheet.close { state.show(.leave(id: id, name: row.name, direct: row.direct)) }
                    }
                }
            }
        }
    }
}

private struct MoveRows: View {
    let state: AppState
    let sheet: SheetScope
    let space: String
    let id: String

    var body: some View {
        MenuRow(Icons.chevronUp, "Move up") { move(.up) }
        MenuRow(Icons.chevronDown, "Move down") { move(.down) }
        MenuRow(Icons.folderMove, "Move to category", opens: true) {
            sheet.close { state.show(.moveTo(spaceId: space, id: id)) }
        }
    }

    private func move(_ place: Place) {
        sheet.close { state.client.server(command: .moveChannel(spaceId: space, roomId: id, place: place)) }
    }
}

private struct PlaceRow: View {
    let sheet: SheetScope
    let icon: Icon
    let name: String
    let place: RoomPlace
    let current: RoomPlace
    let onPlace: (RoomPlace) -> Void

    var body: some View {
        let there = current == place
        MenuRow(icon, there ? "Remove from \(name)" : "Add to \(name)") {
            sheet.close { onPlace(there ? .normal : place) }
        }
    }
}

struct SpaceMenu: View {
    let state: AppState
    let id: String
    let onClosed: () -> Void

    var body: some View {
        let name = state.rooms.spaces.first { $0.id == id }?.name ?? ""
        let hidden = state.preferences.now.hideMutedRooms
        Sheet(title: name, onClosed: onClosed) { sheet in
            MenuRow(Icons.accountPlus, "Invite people") {
                sheet.close { state.page = .invite(id: id) }
            }
            MenuRow(Icons.checkAll, "Mark as read") {
                sheet.close { state.client.changeMembership(change: .markSpaceRead(value: id)) }
            }
            MenuRow(Icons.bellOutline, "Notifications", opens: true) {
                sheet.close { state.show(.notify(id: id, name: name, space: true)) }
            }
            MenuRow(Icons.accountEdit, "Your profile here") {
                sheet.close { state.show(.spaceProfile(id: id, name: name)) }
            }
            MenuRow(Icons.settings, "Space settings") {
                sheet.close { state.page = .roomSettings(id: id) }
            }
            MenuDivider()
            MenuRow(Icons.add, "Create room") {
                sheet.close { state.show(.create(CreateTarget(spaceId: id, parent: nil, kind: .room))) }
            }
            MenuRow(Icons.folderPlus, "Create category") {
                sheet.close { state.show(.create(CreateTarget(spaceId: id, parent: nil, kind: .category))) }
            }
            MenuRow(hidden ? Icons.eye : Icons.eyeOff, hidden ? "Show muted rooms" : "Hide muted rooms") {
                sheet.close {
                    state.preferences.change { $0.hideMutedRooms = !hidden }
                    state.rooms.refresh()
                }
            }
            MenuDivider()
            MenuRow(Icons.doorOpen, "Leave space", danger: true) {
                sheet.close { state.show(.leaveSpace(id: id, name: name)) }
            }
        }
    }
}

struct CategoryMenu: View {
    let state: AppState
    let id: String
    let name: String
    let onClosed: () -> Void

    var body: some View {
        if let space = state.rooms.view.space {
            Sheet(title: name, onClosed: onClosed) { sheet in
                MenuRow(Icons.add, "Create room") {
                    sheet.close { state.show(.create(CreateTarget(spaceId: space, parent: id, kind: .room))) }
                }
                MenuRow(Icons.folderPlus, "Create category inside") {
                    sheet.close { state.show(.create(CreateTarget(spaceId: space, parent: id, kind: .category))) }
                }
                MenuRow(Icons.settings, "Category settings") {
                    sheet.close { state.page = .roomSettings(id: id) }
                }
                MoveRows(state: state, sheet: sheet, space: space, id: id)
                MenuDivider()
                MenuRow(Icons.delete, "Delete category", danger: true) {
                    sheet.close { state.show(.delete(spaceId: space, id: id, name: name, category: true)) }
                }
            }
        }
    }
}

struct MoveSheet: View {
    let state: AppState
    let spaceId: String
    let id: String
    let onClosed: () -> Void

    var body: some View {
        let categories = state.rooms.channelsOf(spaceId).filter { $0.kind == .category && $0.id != id }
        let targets = [(spaceId, "No category")] + categories.map { ($0.id, $0.name) }
        Sheet(title: "Move to category", onClosed: onClosed) { sheet in
            ForEach(targets, id: \.0) { target, name in
                MenuRow(Icons.folderMove, name) {
                    sheet.close {
                        state.client.server(
                            command: .moveChannel(spaceId: spaceId, roomId: id, place: .into(value: target))
                        )
                    }
                }
            }
        }
    }
}
