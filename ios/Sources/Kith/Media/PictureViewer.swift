import KithCore
import SwiftUI

private let maxZoom: CGFloat = 8
private let tapZoom: CGFloat = 3
private let detail: CGFloat = 2
private let closeAfter: CGFloat = 0.18

struct PictureViewer: View {
    let state: AppState
    let image: CoreImage
    let spot: PictureSpot
    let onClosed: () -> Void

    var body: some View {
        Portal { Viewer(state: state, image: image, spot: spot, onClosed: onClosed) }
    }
}

private struct Viewer: View {
    let state: AppState
    let image: CoreImage
    let spot: PictureSpot
    let onClosed: () -> Void
    @State private var bars = true
    @State private var area = CGRect.zero
    @State private var thumbnail: CGRect?
    @State private var open = false
    @State private var moving = true
    @State private var closing = false

    var body: some View {
        let favorite = state.gifs.isFavorite(image.media.key)
        ZStack(alignment: .top) {
            Palette.background.opacity(open ? 1 : 0).ignoresSafeArea()
            Zoomable(
                state: state, media: image.media, preview: spot.picture, area: area, thumbnail: thumbnail,
                open: open, moving: moving, onTap: { bars.toggle() }, onClose: close
            )
            .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { now in
                let first = area.isEmpty
                area = now
                if first && !now.isEmpty { grow() }
            }
            if bars {
                HStack(spacing: 0) {
                    IconButton(Icons.close, "Close", color: Palette.textBright, onClick: close)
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
                .opacity(open ? 1 : 0)
            }
        }
        .ignoresSafeArea(.keyboard)
        .accessibilityAddTraits(.isModal)
        .accessibilityAction(.escape, close)
        .onAppear { UIApplication.shared.hideKeyboard() }
        .onDisappear {
            spot.lent = nil
            spot.picture = nil
        }
    }

    private func place() -> CGRect? {
        guard Motion.on, spot.picture != nil else { return nil }
        return spot.frame(of: image.media.key)?.offsetBy(dx: -area.minX, dy: -area.minY)
    }

    private func grow() {
        thumbnail = place()
        guard thumbnail != nil else {
            open = true
            moving = false
            return
        }
        DispatchQueue.main.async {
            spot.lent = image.media.key
            withAnimation(Motion.move(Motion.Time.open)) { open = true } completion: { moving = false }
        }
    }

    private func close() {
        guard !closing else { return }
        closing = true
        thumbnail = place()
        guard thumbnail != nil else {
            onClosed()
            return
        }
        spot.lent = image.media.key
        withAnimation(Motion.move(Motion.Time.close)) { open = false } completion: {
            spot.lent = nil
            DispatchQueue.main.async(execute: onClosed)
        }
    }
}

func fitted(_ picture: CGSize, in area: CGSize) -> CGRect {
    guard picture.width > 0, picture.height > 0 else { return CGRect(origin: .zero, size: area) }
    let scale = min(area.width / picture.width, area.height / picture.height)
    let size = CGSize(width: picture.width * scale, height: picture.height * scale)
    return CGRect(
        x: (area.width - size.width) / 2, y: (area.height - size.height) / 2,
        width: size.width, height: size.height
    )
}

private struct Placed: ViewModifier, Animatable {
    var frame: CGRect

    nonisolated var animatableData: CGRect.AnimatableData {
        get { frame.animatableData }
        set { frame.animatableData = newValue }
    }

    func body(content: Content) -> some View {
        content
            .frame(width: max(frame.width, 0), height: max(frame.height, 0))
            .clipped()
            .position(x: frame.midX, y: frame.midY)
    }
}

private struct Zoomable: View {
    let state: AppState
    let media: MediaRef
    let preview: LoadedPicture?
    let area: CGRect
    let thumbnail: CGRect?
    let open: Bool
    let moving: Bool
    let onTap: () -> Void
    let onClose: () -> Void
    @State private var zoom: CGFloat = 1
    @State private var shift = CGSize.zero
    @State private var pinchStart: CGFloat?
    @State private var dragStart: CGSize?
    @Environment(\.displayScale) private var scale

    private var size: CGSize { area.size }

    var body: some View {
        ZStack {
            if !area.isEmpty {
                let pixels = Int(size.width * scale * detail)
                Loaded(store: state.pictures, media: media, variant: false, width: max(pixels, 1)) { slot in
                    if slot.failed {
                        KithText("Couldn't load this picture.")
                    } else if let picture = slot.picture ?? preview {
                        let full = fitted(picture.still.size, in: size)
                        PictureView(picture: picture)
                            .modifier(Placed(frame: open ? full : thumbnail ?? full))
                            .scaleEffect(open ? zoom : 1)
                            .offset(open ? shift : .zero)
                        if slot.picture == nil, !moving { Dots() }
                    } else {
                        Dots()
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .contentShape(Rectangle())
        .onTapGesture(count: 2) {
            withAnimation(Motion.zoom) {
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
                    withAnimation(Motion.zoom) { shift = .zero }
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
