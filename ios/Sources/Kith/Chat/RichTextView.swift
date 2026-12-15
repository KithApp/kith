import KithCore
import SwiftUI

private let quoteBar: CGFloat = 2
private let listIndent: CGFloat = 20
private let markerWidth: CGFloat = 18
private let cellWidth: CGFloat = 220
private let emoticonScale: CGFloat = 1.5
private let jumboSize: CGFloat = 44
private let headingSizes: [CGFloat] = [22, 20, 18]

struct RichTextView: View {
    let text: PreparedText
    let revealed: Set<Int>
    var style = TypeStyle.body
    var onReveal: (Int) -> Void = { _ in }

    private var base: TypeStyle {
        text.jumbo ? style.with(size: jumboSize) : style
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(text.parts.enumerated()), id: \.offset) { _, part in
                switch part {
                case .plain(let block, let passage): plain(block, passage)
                case .table(let lines): table(lines)
                }
            }
        }
        .environment(\.openURL, OpenURLAction { url in
            guard url.scheme == spoilerScheme, let secret = Int(url.absoluteString.dropFirst(spoilerScheme.count + 1)) else {
                return .systemAction
            }
            onReveal(secret)
            return .handled
        })
    }

    @ViewBuilder private func plain(_ block: Block, _ passage: Passage) -> some View {
        let quoted = block.quoted || block.kind == .quote
        let inner = blockBody(block, passage, quoted ? base.with(color: Palette.textSecondary) : base)
            .padding(.leading, listIndent * CGFloat(block.indent))
        if quoted {
            inner
                .padding(.leading, Sizes.gap + quoteBar)
                .overlay(alignment: .leading) { Palette.dim.frame(width: quoteBar) }
        } else {
            inner
        }
    }

    @ViewBuilder
    private func blockBody(_ block: Block, _ passage: Passage, _ style: TypeStyle) -> some View {
        switch block.kind {
        case .rule:
            Palette.popoverLine.frame(height: Sizes.line).padding(.vertical, Sizes.gap)
        case .heading:
            let level = max(Int(block.level), 1) - 1
            let size = level < headingSizes.count ? headingSizes[level] : style.size
            PassageText(
                passage: passage,
                revealed: revealed,
                style: style.with(face: .semibold, size: size, color: Palette.textBright)
            )
            .padding(.vertical, Sizes.gap / 2)
        case .code:
            VStack(alignment: .leading, spacing: 0) {
                if let language = block.language { KithText(language, style: .small) }
                ScrollView(.horizontal) {
                    PassageText(passage: passage, revealed: revealed, style: .code, wraps: false)
                }
                .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            }
            .padding(Sizes.fieldPadding)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Palette.surface, in: Shapes.small)
            .padding(.vertical, Sizes.gap / 2)
        case .listItem:
            HStack(alignment: .firstTextBaseline, spacing: Sizes.gap / 2) {
                KithText(block.number.map { "\($0)." } ?? "\u{2022}", style: style, color: Palette.textSecondary)
                    .frame(minWidth: markerWidth, alignment: .leading)
                PassageText(passage: passage, revealed: revealed, style: style)
            }
        default:
            PassageText(passage: passage, revealed: revealed, style: style)
        }
    }

    private func table(_ lines: [TableLine]) -> some View {
        let columns = lines.map(\.cells.count).max() ?? 0
        return ScrollView(.horizontal) {
            Grid(horizontalSpacing: 0, verticalSpacing: 0) {
                ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                    GridRow {
                        ForEach(0..<columns, id: \.self) { column in
                            cell(line, column)
                        }
                    }
                }
            }
            .clipShape(Shapes.small)
        }
        .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
        .padding(.vertical, Sizes.gap / 2)
    }

    private func cell(_ line: TableLine, _ column: Int) -> some View {
        let style = line.header ? base.with(face: .semibold, color: Palette.textBright) : base
        return Group {
            if column < line.cells.count {
                PassageText(passage: line.cells[column], revealed: revealed, style: style, wraps: false)
            } else {
                Text(verbatim: " ")
            }
        }
        .frame(maxWidth: cellWidth, alignment: .leading)
        .padding(.horizontal, Sizes.fieldPadding)
        .padding(.vertical, Sizes.gap / 2)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(line.header ? Palette.field : Palette.surface)
    }
}

struct PassageText: View {
    let passage: Passage
    let revealed: Set<Int>
    var style = TypeStyle.body
    var wraps = true
    @Environment(\.emojiImages) private var images
    @Environment(\.displayScale) private var scale

    var body: some View {
        let pieces = passage.pieces(revealed, size: style.size)
        let emoticon = style.size * emoticonScale
        return pieces.reduce(Text(verbatim: "")) { shown, piece in
            switch piece {
            case .text(let text): return shown + Text(text)
            case .emoticon(let media, let alt):
                return shown + emoticonText(media, alt: alt, size: emoticon)
            }
        }
        .type(style)
        .lineLimit(wraps ? nil : 1)
        .fixedSize(horizontal: !wraps, vertical: true)
        .textSelection(.disabled)
        .onAppear { load(pieces, emoticon) }
        .onDisappear { release(pieces, emoticon) }
    }

    private func pixels(_ size: CGFloat) -> Int { Int((size * scale).rounded(.up)) }

    private func emoticonText(_ media: MediaRef, alt: String, size: CGFloat) -> Text {
        guard let picture = images?.slot(media, false, width: pixels(size)).picture else {
            return Text(verbatim: alt)
        }
        let image = picture.still
        let height = size
        let width = image.size.height > 0 ? height * image.size.width / image.size.height : height
        let drawn = UIGraphicsImageRenderer(size: CGSize(width: width, height: height)).image { _ in
            image.draw(in: CGRect(x: 0, y: 0, width: width, height: height))
        }
        return Text(Image(uiImage: drawn)).baselineOffset(-height * 0.2).accessibilityLabel(alt)
    }

    private func load(_ pieces: [Piece], _ size: CGFloat) {
        for case .emoticon(let media, _) in pieces {
            images?.appeared(media, false, width: pixels(size))
        }
    }

    private func release(_ pieces: [Piece], _ size: CGFloat) {
        for case .emoticon(let media, _) in pieces {
            images?.disappeared(media, false, width: pixels(size))
        }
    }
}

struct Emoticon: View {
    let media: MediaRef
    let alt: String
    var size: CGFloat = 32
    @Environment(\.emojiImages) private var images
    @Environment(\.displayScale) private var scale

    var body: some View {
        Group {
            if let images {
                Loaded(store: images, media: media, variant: false, width: Int(size * scale)) { slot in
                    if let picture = slot.picture {
                        PictureView(picture: picture, contentMode: .fit)
                    } else {
                        Palette.field.clipShape(Shapes.small)
                    }
                }
            }
        }
        .frame(width: size, height: size)
        .accessibilityLabel(alt)
    }
}
