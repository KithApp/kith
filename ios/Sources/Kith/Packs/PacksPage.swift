import KithCore
import SwiftUI

func packName(_ pack: ManagedPack) -> String {
    if let name = pack.name { return name }
    switch pack.pack {
    case .personal: return "Your emoji"
    case .room: return "Emoji pack"
    }
}

func place(_ pack: ManagedPack) -> String {
    if pack.pack == .personal { return "Your personal pack, in every room" }
    let room = pack.roomName ?? ""
    return pack.enabledGlobally ? "In \(room), turned on for you everywhere" : "In \(room)"
}

struct PacksPage: View {
    let state: AppState
    let roomId: String?
    let onBack: () -> Void
    @State private var open: PackRef?
    @State private var last: PackRef?

    var body: some View {
        SlidingPane(open: open != nil, onClose: { open = nil }) {
            PackList(state: state, roomId: roomId, back: onBack) { open = $0 }
        } above: {
            if let pack = state.packs.library?.packs.first(where: { $0.pack == last }) {
                PackPage(state: state, pack: pack) { open = nil }
            } else {
                SettingsPage("Emoji pack", hint: nil, onBack: { open = nil }) { Note("This pack is gone.") }
            }
        }
        .onChange(of: open) { _, now in if let now { last = now } }
        .task(id: roomId) { state.packs.load(roomId) }
    }
}

private struct PackList: View {
    let state: AppState
    let roomId: String?
    let back: () -> Void
    let onOpen: (PackRef) -> Void
    @State private var creating = false

    var body: some View {
        SettingsPage(
            "Emoji",
            hint: roomId == nil
                ? "Your emoji and stickers, and the packs of your rooms and spaces."
                : "Emoji packs here. Everyone here can use them.",
            onBack: back
        ) {
            if let library = state.packs.library {
                if library.packs.isEmpty { Note("No emoji packs here yet.") }
                ForEach(library.packs, id: \.pack) { pack in
                    ListRow(
                        packName(pack),
                        detail: "\(pack.entries.count) emoji\n\(place(pack))",
                        onClick: { onOpen(pack.pack) },
                        leading: { PackPicture(pack: pack) }
                    )
                }
                if !library.rooms.isEmpty {
                    SettingsGroup("New pack") {
                        Note("A pack lives in a room or space. Everyone there can use its emoji, and people can turn it on for every room.")
                        KithButton("New pack") { create(library.rooms) }
                    }
                }
            } else {
                Note("Loading emoji packs")
            }
        }
        .overlay {
            if creating {
                Sheet(title: "Where does the pack go?", onClosed: { creating = false }) { sheet in
                    ForEach(state.packs.library?.rooms ?? [], id: \.roomId) { room in
                        MenuRow(Icons.channel, room.name) { sheet.close { ask(room) } }
                    }
                }
            }
        }
    }

    private func create(_ rooms: [PackRoom]) {
        if rooms.count == 1 { ask(rooms[0]) } else { creating = true }
    }

    private func ask(_ room: PackRoom) {
        state.show(
            .asked(
                AskedForm(
                    title: "New emoji pack",
                    hint: "It goes into \(room.name).",
                    accept: "Create",
                    inputs: [FormInput(label: "Pack name")]
                ) { values, _ in
                    state.client.emoji(command: .createPack(roomId: room.roomId, name: values[0], image: nil))
                }
            )
        )
    }
}

struct PackPicture: View {
    let pack: ManagedPack

    var body: some View {
        Avatar(packName(pack), pack.avatar ?? pack.entries.first?.emoji.media, size: Sizes.avatarTimeline)
    }
}
