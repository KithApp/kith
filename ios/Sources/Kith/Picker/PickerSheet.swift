import KithCore
import SwiftUI

private let height: CGFloat = 0.78
private let shortHeight: CGFloat = 1
private let shortWindow: CGFloat = 480
private let tones: UInt8 = 6

enum PickerTab: CaseIterable {
    case emoji, gifs, stickers

    var label: String {
        switch self {
        case .emoji: "Emoji"
        case .gifs: "GIFs"
        case .stickers: "Stickers"
        }
    }

    var hint: String {
        switch self {
        case .emoji: "Search emoji"
        case .gifs: "Search GIFs"
        case .stickers: "Search stickers"
        }
    }
}

struct PickerTarget {
    let emoji: (Emoji) -> Void
    let gif: ((Gif, GifView) -> Void)?
    let sticker: ((Sticker) -> Void)?

    init(
        emoji: @escaping (Emoji) -> Void,
        gif: ((Gif, GifView) -> Void)? = nil,
        sticker: ((Sticker) -> Void)? = nil
    ) {
        self.emoji = emoji
        self.gif = gif
        self.sticker = sticker
    }
}

struct PickerSheet: View {
    let state: AppState
    let target: PickerTarget
    let onClosed: () -> Void
    @State private var tab = PickerTab.emoji
    @State private var gifView = GifView.favorites
    @State private var toning = false
    @State private var held: Emoji?
    @State private var heldGif: Gif?
    @State private var tagged: Gif?
    @State private var search = ""

    var body: some View {
        let emoji = state.emoji
        ZStack {
            Sheet(scrolls: false, onClosed: onClosed) { sheet in
                VStack(spacing: Sizes.gap / 2) {
                    if target.gif != nil {
                        ChoiceBar(
                            labels: PickerTab.allCases.map(\.label),
                            selected: PickerTab.allCases.firstIndex(of: tab) ?? 0
                        ) { tab = PickerTab.allCases[$0] }
                    }
                    HStack(spacing: 0) {
                        Field(text: $search, tab == .gifs ? gifView.hint : tab.hint, keyboard: .search, icon: Icons.search)
                        if tab == .emoji {
                            IconButton(Icons.account, "Skin tone", selected: toning) { toning.toggle() }
                        }
                    }
                    if toning && tab == .emoji {
                        ToneRow { tone in
                            emoji.setTone(tone)
                            toning = false
                        }
                    }
                    content(sheet).frame(maxWidth: .infinity, maxHeight: .infinity)
                }
                .containerRelativeFrame(.vertical) { length, _ in
                    length * (length < shortWindow ? shortHeight : height)
                }
            }
            if let held {
                EmojiMenu(state: state, emoji: held) { self.held = nil }
            }
            if let gif = heldGif {
                GifMenu(model: state.gifs, gif: gif, onTag: {
                    tagged = gif
                    heldGif = nil
                }) { heldGif = nil }
            }
            if let tagged {
                TagSheet(model: state.gifs, gif: tagged) { self.tagged = nil }
            }
        }
        .task { emoji.ensurePacks() }
    }

    @ViewBuilder
    private func content(_ sheet: SheetScope) -> some View {
        switch tab {
        case .emoji:
            EmojiGrid(
                model: state.emoji,
                query: search,
                onPick: { picked in
                    state.emoji.used(picked)
                    target.emoji(picked)
                    if target.gif == nil { sheet.close() }
                },
                onLongPick: { held = $0 }
            )
        case .gifs:
            GifGrid(
                model: state.gifs,
                view: gifView,
                onView: { gifView = $0 },
                query: search,
                onQuery: { search = $0 },
                onPick: { gif in
                    let view = gifView
                    sheet.close { target.gif?(gif, view) }
                },
                onLongPick: { heldGif = $0 }
            )
        case .stickers:
            StickerGrid(
                model: state.emoji,
                query: search,
                onPick: { sticker in sheet.close { target.sticker?(sticker) } },
                onLongPick: { held = $0.emoji }
            )
        }
    }
}

private struct ToneRow: View {
    let onPick: (UInt8) -> Void

    var body: some View {
        HStack(spacing: 0) {
            ForEach(0..<tones, id: \.self) { tone in
                EmojiCell(emoji: toneSample(tone: tone), size: Sizes.avatarList) { onPick(tone) }
            }
        }
    }
}

private struct EmojiMenu: View {
    let state: AppState
    let emoji: Emoji
    let onClosed: () -> Void

    var body: some View {
        let model = state.emoji
        let favorite = model.isFavorite(emoji)
        let title = emoji.shortcode.map { ":\($0.trimmingCharacters(in: [":"])):" } ?? emoji.key
        Sheet(title: title, onClosed: onClosed) { sheet in
            MenuRow(
                favorite ? Icons.star : Icons.starOutline,
                favorite ? "Remove from favorites" : "Add to favorites"
            ) { sheet.close { model.setFavorite(emoji, !favorite) } }
            if emoji.media != nil {
                MenuRow(Icons.copy, "Copy to pack", opens: true) {
                    sheet.close {
                        let source = model.sticker(emoji.key).map(sourceOf) ?? sourceOf(emoji)
                        state.show(.copyEmoji([source]))
                    }
                }
            }
        }
    }
}

private struct GifMenu: View {
    let model: GifModel
    let gif: Gif
    let onTag: () -> Void
    let onClosed: () -> Void

    var body: some View {
        let favorite = model.isFavorite(gif.url)
        Sheet(onClosed: onClosed) { sheet in
            MenuRow(
                favorite ? Icons.star : Icons.starOutline,
                favorite ? "Remove from favorites" : "Add to favorites"
            ) { sheet.close { model.setFavorite(gif, !favorite) } }
            if favorite {
                MenuRow(Icons.flag, "Tags", opens: true, onClick: onTag)
            }
        }
    }
}
