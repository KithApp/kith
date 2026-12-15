import AVKit
import KithCore
import SwiftUI

private let hideAfter = Duration.seconds(3)

struct VideoScreen: View {
    let state: AppState
    let media: MediaRef
    let name: String
    let onClosed: () -> Void
    @State private var player: AVPlayer?
    @State private var failed = false
    @State private var playing = false
    @State private var bars = true

    var body: some View {
        let file = state.files.opened(media.key)
        Portal {
            ZStack(alignment: .top) {
                Palette.background.ignoresSafeArea()
                if let player {
                    VideoPlayer(player: player)
                        .ignoresSafeArea(edges: .bottom)
                        .simultaneousGesture(TapGesture().onEnded { bars.toggle() })
                        .onReceive(player.publisher(for: \.timeControlStatus)) { playing = $0 == .playing }
                        .onReceive(player.publisher(for: \.currentItem?.status)) { status in
                            failed = status == .failed
                        }
                }
                if failed {
                    KithText("Kith can't play this video. Save it and try another app.", align: .center)
                        .padding(Sizes.padding)
                        .frame(maxHeight: .infinity)
                } else if player == nil {
                    Dots().frame(maxHeight: .infinity)
                }
                if bars || failed || player == nil { topBar }
            }
            .accessibilityAddTraits(.isModal)
            .accessibilityAction(.escape, onClosed)
            .onAppear {
                UIApplication.shared.hideKeyboard()
                state.files.use(media, name, .play)
            }
            .onDisappear { player?.pause() }
            .task(id: file) {
                guard let file, player == nil else { return }
                let opened = AVPlayer(url: file)
                player = opened
                opened.play()
            }
            .task(id: bars && playing) {
                guard bars, playing else { return }
                try? await Task.sleep(for: hideAfter)
                if !Task.isCancelled { bars = false }
            }
        }
    }

    private var topBar: some View {
        HStack(spacing: 0) {
            IconButton(Icons.close, "Close", color: Palette.textBright, onClick: onClosed)
            Line(name, style: .title)
                .padding(.horizontal, Sizes.gap)
                .frame(maxWidth: .infinity, alignment: .leading)
            IconButton(Icons.download, "Save", color: Palette.textBright) {
                state.files.use(media, name, .save)
            }
        }
        .padding(.horizontal, Sizes.gap / 2)
        .background(Palette.scrim.ignoresSafeArea(edges: .top))
    }
}
