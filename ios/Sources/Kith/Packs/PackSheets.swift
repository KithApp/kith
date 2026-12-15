import KithCore
import SwiftUI

struct EntrySheet: View {
    let state: AppState
    let pack: ManagedPack
    let entry: PackEntry
    let onClosed: () -> Void
    @State private var copying = false
    @State private var replacing = false

    var body: some View {
        let model = state.packs
        let ref = pack.pack
        let code = entry.shortcode
        if copying {
            CopySheet(state: state, from: ref, codes: [code], movable: pack.editable, onClosed: onClosed)
        } else {
            Sheet(title: ":\(code):", onClosed: onClosed) { sheet in
                MenuRow(Icons.edit, "Change the shortcode") {
                    sheet.close {
                        state.show(
                            .asked(
                                AskedForm(
                                    title: "Change the shortcode",
                                    hint: "Lowercase letters, digits, _, - and +.",
                                    accept: "Save",
                                    inputs: [FormInput(label: "Shortcode", given: code)]
                                ) { values, _ in
                                    rename(code, values[0].trimmingCharacters(in: [":"]))
                                }
                            )
                        )
                    }
                }
                MenuRow(Icons.quote, "Change the description") {
                    sheet.close {
                        state.show(
                            .asked(
                                AskedForm(
                                    title: "Describe :\(code):",
                                    hint: "Search finds it by these words too.",
                                    accept: "Save",
                                    inputs: [FormInput(label: "Description", given: entry.image.body ?? "")]
                                ) { values, _ in
                                    model.edit(ref, [.setBody(shortcode: code, body: values[0])])
                                }
                            )
                        )
                    }
                }
                MenuRow(Icons.image, "Replace image") { replacing = true }
                MenuRow(Icons.copy, "Copy to another pack", opens: true) { copying = true }
                MenuRow(Icons.delete, "Delete", danger: true) {
                    sheet.close { model.edit(ref, [.remove(value: [code])]) }
                }
            }
            .picturePicker($replacing, toasts: state.toasts) { path in
                model.edit(ref, [.replaceImage(shortcode: code, path: path)])
                onClosed()
            }
        }
    }

    private func rename(_ from: String, _ to: String) {
        guard from != to else { return }
        let taken = pack.entries.contains { $0.shortcode == to }
        if let problem = problemText(shortcodeProblem(code: to, taken: taken), to) {
            state.toasts.error(problem)
        } else {
            state.packs.edit(pack.pack, [.renameEmoji(from: from, to: to)])
        }
    }
}

struct CopySheet: View {
    let state: AppState
    let from: PackRef
    let codes: [String]
    let movable: Bool
    let onClosed: () -> Void
    @State private var move = false

    var body: some View {
        let packs = (state.packs.library?.packs ?? []).filter { $0.editable && $0.pack != from }
        Sheet(title: move ? "Move to" : "Copy to", onClosed: onClosed) { sheet in
            if movable {
                SwitchRow("Take them out of this pack", on: move) { move = $0 }
            }
            if packs.isEmpty { Note("You can edit no other pack here.") }
            ForEach(packs, id: \.pack) { pack in
                ListRow(
                    packName(pack),
                    detail: place(pack),
                    onClick: {
                        sheet.close {
                            state.client.emoji(
                                command: .copyEmoji(from: from, to: pack.pack, shortcodes: codes, keep: !move)
                            )
                        }
                    },
                    leading: { PackPicture(pack: pack) }
                )
            }
        }
        .task { if state.packs.library == nil { state.packs.load(nil) } }
    }
}
