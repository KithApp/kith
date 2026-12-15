import KithCore
import SwiftUI

private let cell: CGFloat = 56
private let usages: [(PackUsage, String)] = [(.emoticon, "Emoji"), (.sticker, "Stickers"), (.both, "Both")]

struct PackPage: View {
    let state: AppState
    let pack: ManagedPack
    let back: () -> Void
    @State private var marked: Set<String> = []
    @State private var chosen: PackEntry?
    @State private var copying = false

    var body: some View {
        let model = state.packs
        let ref = pack.pack
        let selected = pack.entries.map(\.shortcode).filter { marked.contains($0) }
        SettingsPage(packName(pack), hint: place(pack), onBack: back) {
            if ref != .personal {
                SwitchRow("Use in every room", on: pack.enabledGlobally) {
                    state.client.emoji(command: .enablePack(pack: ref, on: $0))
                }
            }
            if pack.editable { PackActions(state: state, pack: pack, back: back) }
            if let progress = model.progress { Note(progress) }
            SettingsGroup("\(pack.entries.count) emoji") {
                if selected.isEmpty {
                    Note(
                        pack.entries.isEmpty ? "No emoji yet."
                            : pack.editable ? "Tap an emoji to edit it. Hold to pick several."
                            : "You can't edit this pack. Tap the ones you want to copy."
                    )
                } else {
                    HStack(spacing: Sizes.gap) {
                        KithButton("Clear \(selected.count)", kind: .quiet) { marked = [] }
                        KithButton("Copy") { copying = true }
                        if pack.editable {
                            KithButton("Delete", kind: .danger) {
                                model.edit(ref, [.remove(value: selected)])
                                marked = []
                            }
                        }
                    }
                    .padding(.vertical, Sizes.gap)
                }
                LazyVGrid(columns: [GridItem(.adaptive(minimum: cell, maximum: cell), spacing: 0)], spacing: 0) {
                    ForEach(pack.entries, id: \.shortcode) { entry in
                        let code = entry.shortcode
                        EmojiCell(emoji: entry.emoji, size: cell, onClick: {
                            if marked.isEmpty && pack.editable { chosen = entry } else { toggle(code) }
                        }) { toggle(code) }
                        .frame(width: cell, height: cell)
                        .background(marked.contains(code) ? Palette.selected : Palette.background, in: Shapes.small)
                        .accessibilityAddTraits(marked.contains(code) ? .isSelected : [])
                    }
                }
            }
        }
        .overlay {
            if let entry = chosen {
                EntrySheet(state: state, pack: pack, entry: entry) { chosen = nil }
            }
            if copying {
                CopySheet(state: state, from: ref, codes: selected, movable: pack.editable) {
                    copying = false
                    marked = []
                }
            }
        }
        .onChange(of: ref) { _, _ in
            marked = []
            chosen = nil
            copying = false
        }
    }

    private func toggle(_ code: String) {
        if marked.contains(code) { marked.remove(code) } else { marked.insert(code) }
    }
}

private struct PackActions: View {
    let state: AppState
    let pack: ManagedPack
    let back: () -> Void
    @State private var adding = false
    @State private var picking = false

    var body: some View {
        let model = state.packs
        let ref = pack.pack
        ActionRow(
            "Add images",
            detail: "The shortcode comes from the file name.",
            action: "Add",
            primary: true
        ) { adding = true }
        .uploadImporter($adding, types: [.image], several: true) { model.upload(pack, $0) }
        ActionRow("Name", detail: packName(pack), action: "Rename") {
            state.show(
                .asked(
                    AskedForm(
                        title: "Rename the pack",
                        hint: "People see it in the emoji picker.",
                        accept: "Save",
                        inputs: [FormInput(label: "Pack name", given: pack.name ?? "")]
                    ) { values, _ in model.edit(ref, [.rename(value: values[0])]) }
                )
            )
        }
        ActionRow("Picture", detail: "Shown next to the name of the pack.", action: "Change") { picking = true }
            .picturePicker($picking, toasts: state.toasts) { model.edit(ref, [.setAvatar(value: $0)]) }
        SettingsGroup("Use as") {
            ChoiceBar(
                labels: usages.map(\.1),
                selected: usages.firstIndex { $0.0 == pack.usage } ?? 0
            ) { model.edit(ref, [.setUsage(value: usages[$0].0)]) }
        }
        if ref != .personal {
            ActionRow(
                "Delete pack",
                detail: "All its emoji are gone for everyone.",
                action: "Delete",
                danger: true
            ) {
                state.show(
                    .confirm(
                        title: "Delete this pack?",
                        accept: "Delete",
                        hint: "Delete this pack and all its emoji for everyone?",
                        danger: true,
                        onAccept: {
                            model.edit(ref, [.delete])
                            back()
                        }
                    )
                )
            }
        }
    }
}
