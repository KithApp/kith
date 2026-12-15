import KithCore
import SwiftUI

private let maxZoom: CGFloat = 8
private let tapZoom: CGFloat = 3
private let detail: CGFloat = 2
private let closeAfter: CGFloat = 0.18

struct PictureViewer: View {
    let state: AppState
    let image: CoreImage
    let onClosed: () -> Void
    @State private var bars = true

    var body: some View {
        let favorite = state.gifs.isFavorite(image.media.key)
        Portal {
            ZStack(alignment: .top) {
                Palette.background.ignoresSafeArea()
                Zoomable(state: state, media: image.media, onTap: { bars.toggle() }, onClose: onClosed)
                if bars {
                    HStack(spacing: 0) {
                        IconButton(Icons.close, "Close", color: Palette.textBright, onClick: onClosed)
                        Line(image.name, style: .title)
                            .padding(.horizontal, Sizes.gap)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        IconButton(
                            favorite ? Icons.star : Icons.starOutline,
                            favorite ? "Remove from favorites" : "Add to favorites",
                            color: Palette.textBright
                        ) { state.gifs.toggleFavorite(gifOf(image)) }
                        IconButton(Icons.download, "Save", color: Palette.textBright) {
                            state.files.use(image.media, image.name, .save)
                        }
                    }
                    .padding(.horizontal, Sizes.gap / 2)
                    .background(Palette.scrim.ignoresSafeArea(edges: .top))
                }
            }
            .accessibilityAddTraits(.isModal)
            .accessibilityAction(.escape, onClosed)
            .onAppear { UIApplication.shared.hideKeyboard() }
        }
    }
}

private struct Zoomable: View {
    let state: AppState
    let media: MediaRef
    let onTap: () -> Void
    let onClose: () -> Void
    @State private var zoom: CGFloat = 1
    @State private var shift = CGSize.zero
    @State private var pinchStart: CGFloat?
    @State private var dragStart: CGSize?
    @State private var size = CGSize(width: 1, height: 1)
    @Environment(\.displayScale) private var scale

    var body: some View {
        let pixels = Int(size.width * scale * detail)
        ZStack {
            Loaded(store: state.pictures, media: media, variant: false, width: max(pixels, 1)) { slot in
                if let picture = slot.picture {
                    PictureView(picture: picture, contentMode: .fit)
                        .scaleEffect(zoom)
                        .offset(shift)
                } else if slot.failed {
                    KithText("Couldn't load this picture.")
                } else {
                    Dots()
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .contentShape(Rectangle())
        .onGeometryChange(for: CGSize.self) { $0.size } action: { size = $0 }
        .onTapGesture(count: 2) {
            withAnimation(.easeOut(duration: 0.2)) {
                zoom = zoom > 1 ? 1 : tapZoom
                shift = .zero
            }
        }
        .onTapGesture(perform: onTap)
        .gesture(pinch.simultaneously(with: drag))
    }

    private var pinch: some Gesture {
        MagnifyGesture()
            .onChanged { change in
                let start = pinchStart ?? zoom
                pinchStart = start
                zoom = min(max(start * change.magnification, 1), maxZoom)
                shift = limit(shift)
            }
            .onEnded { _ in pinchStart = nil }
    }

    private var drag: some Gesture {
        DragGesture()
            .onChanged { change in
                let start = dragStart ?? shift
                dragStart = start
                let wanted = CGSize(
                    width: start.width + change.translation.width,
                    height: start.height + change.translation.height
                )
                shift = zoom > 1 ? limit(wanted) : CGSize(width: 0, height: wanted.height)
            }
            .onEnded { _ in
                dragStart = nil
                guard zoom == 1 else { return }
                if abs(shift.height) > size.height * closeAfter {
                    onClose()
                } else {
                    withAnimation(.easeOut(duration: 0.2)) { shift = .zero }
                }
            }
    }

    private func limit(_ wanted: CGSize) -> CGSize {
        let room = CGSize(width: size.width * (zoom - 1) / 2, height: size.height * (zoom - 1) / 2)
        return CGSize(
            width: min(max(wanted.width, -room.width), room.width),
            height: min(max(wanted.height, -room.height), room.height)
        )
    }
}
