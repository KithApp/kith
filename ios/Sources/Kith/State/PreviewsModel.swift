import KithCore
import SwiftUI

private let maxKept = 256
private let imageWidth = 1080

struct Preview {
    let url: String
    let site: String?
    let title: String?
    let description: String?
    let picture: LoadedPicture?
    let media: MediaRef?
    let width: UInt32?
    let height: UInt32?
    let gif: Gif?
}

@MainActor @Observable
final class PreviewsModel {
    @ObservationIgnored private let client: Client
    @ObservationIgnored private let preferences: Preferences
    @ObservationIgnored private let roomIsEncrypted: () -> Bool
    @ObservationIgnored private var asked: Set<String> = []
    private var ready: [String: Preview] = [:]

    init(_ client: Client, _ preferences: Preferences, roomIsEncrypted: @escaping () -> Bool) {
        self.client = client
        self.preferences = preferences
        self.roomIsEncrypted = roomIsEncrypted
    }

    func get(_ url: String) -> Preview? { preferences.now.linkPreviews ? ready[url] : nil }

    func load(_ url: String) {
        guard preferences.now.linkPreviews, !asked.contains(url), parseLink(link: url) == nil else {
            return
        }
        if asked.count > maxKept {
            asked.removeAll()
            ready.removeAll()
        }
        asked.insert(url)
        client.gifs(command: .loadEmbed(value: url))
    }

    func embedLoaded(_ url: String, _ embed: Embed?) {
        guard let embed else {
            if !roomIsEncrypted() || preferences.now.encryptedLinkPreviews {
                client.previewLink(url: url)
            }
            return
        }
        Task {
            let image = embed.image
            let picture = await Task.detached { image.flatMap { decode($0, width: imageWidth) } }.value
            ready[url] = Preview(
                url: embed.url,
                site: embed.site,
                title: embed.title,
                description: embed.description,
                picture: picture,
                media: nil,
                width: embed.width > 0 ? embed.width : nil,
                height: embed.height > 0 ? embed.height : nil,
                gif: picture == nil ? nil : gif(embed)
            )
        }
    }

    func linkPreviewed(_ url: String, _ preview: LinkPreview?) {
        guard let preview, preview.title != nil || preview.image != nil else { return }
        ready[url] = Preview(
            url: url,
            site: preview.site,
            title: preview.title,
            description: preview.description,
            picture: nil,
            media: preview.image,
            width: preview.width,
            height: preview.height,
            gif: nil
        )
    }

    private func gif(_ embed: Embed) -> Gif? {
        guard embed.mediaOnly, let source = embed.imageUrl else { return nil }
        return Gif(
            url: embed.url,
            src: source,
            width: embed.width,
            height: embed.height,
            klipySlug: nil,
            unavailable: false,
            encrypted: nil
        )
    }
}
