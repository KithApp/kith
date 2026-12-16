import KithCore
import SwiftUI

private let cardWidth: CGFloat = 420

struct MessageContent: View {
    let row: TextRow
    let opened: Opened
    @Environment(\.chatActions) private var actions
    @Environment(\.previews) private var previews

    private var message: Message { row.message }

    private var color: Color {
        switch message.state {
        case .sending: Palette.dim
        case .failed: Palette.error
        case .sent: message.notice ? Palette.textSecondary : Palette.text
        }
    }

    var body: some View {
        let preview = row.link.flatMap { previews?.get($0) }
        let onlyLink = preview?.gif != nil
            && plainOf(message).trimmingCharacters(in: .whitespacesAndNewlines) == preview?.url
        VStack(alignment: .leading, spacing: 0) {
            if let text = row.text, !onlyLink {
                RichTextView(
                    text: text,
                    opened: opened,
                    style: .body.with(color: color),
                    onReveal: { actions?.reveal(row.key, $0) },
                    onToggleCode: { actions?.toggleCode(row.key, $0) },
                    onCopy: { actions?.copy($0) }
                )
            }
            bodyView
            if let preview { LinkCard(preview: preview) }
        }
        .task(id: row.link) { if let link = row.link { previews?.load(link) } }
    }

    @ViewBuilder private var bodyView: some View {
        switch message.body {
        case .text: EmptyView()
        case .image(let image): PictureAttachment(image: image)
        case .video(let video): VideoAttachment(video: video)
        case .audio(let audio): AudioCard(audio: audio)
        case .file(let file): FileCard(file: file)
        case .poll(let poll): PollCard(poll: poll, id: message.id, own: message.own)
        case .location(let place, let text):
            Card(
                icon: Icons.mapMarker,
                title: text,
                detail: "Opens openstreetmap.org",
                onClick: place.map { place in { actions?.openLink(mapLink(place)) } }
            )
        case .undecryptable(let reason): KithText(undecryptableText(reason), color: Palette.muted)
        case .redacted(let deletion): KithText(deletedText(deletion), color: Palette.muted)
        case .unsupported: KithText("Kith can't show this message.", color: Palette.muted)
        }
    }

    private func deletedText(_ deletion: Deletion) -> String {
        let by = deletion.by.flatMap { $0 == message.senderId ? nil : $0 }
        let text = by.map { "Deleted by \(localPart($0))." }
            ?? (message.own ? "You deleted this message." : "Message deleted.")
        let reason = deletion.reason?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return reason.isEmpty ? text : "\(text) Reason: \(reason)"
    }
}

private struct FileCard: View {
    let file: KithCore.File
    @Environment(\.chatActions) private var actions

    var body: some View {
        let progress = actions?.files.loading[file.media.key]
        let detail = progress.map { "Loading \(Int($0 * 100))%" } ?? sizeLabel(file.size)
        Card(
            icon: Icons.file,
            title: file.name,
            detail: detail,
            onClick: { actions?.useFile(file.media, file.name, .open) }
        ) {
            IconButton(Icons.download, "Save \(file.name)") {
                actions?.useFile(file.media, file.name, .save)
            }
        }
    }
}

struct Card<Trailing: View>: View {
    let icon: Icon
    let title: String
    let detail: String
    let onClick: (() -> Void)?
    let trailing: Trailing

    init(
        icon: Icon,
        title: String,
        detail: String,
        onClick: (() -> Void)?,
        @ViewBuilder trailing: () -> Trailing = { EmptyView() }
    ) {
        self.icon = icon
        self.title = title
        self.detail = detail
        self.onClick = onClick
        self.trailing = trailing()
    }

    var body: some View {
        let card = HStack(spacing: Sizes.fieldPadding) {
            Glyph(icon)
            VStack(alignment: .leading, spacing: 0) {
                KithText(title, lines: 2)
                if !detail.isEmpty { KithText(detail, style: .small) }
            }
            .padding(.vertical, Sizes.gap)
            .padding(.trailing, Sizes.fieldPadding)
            .frame(maxWidth: .infinity, alignment: .leading)
            trailing
        }
        .padding(.leading, Sizes.fieldPadding)
        .frame(maxWidth: cardWidth, minHeight: Sizes.row, alignment: .leading)
        .background(Palette.field, in: Shapes.small)
        .padding(.top, Sizes.gap / 2)
        if let onClick { card.messageTap(onTap: onClick) } else { card }
    }
}
