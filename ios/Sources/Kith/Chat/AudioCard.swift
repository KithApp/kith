import KithCore
import SwiftUI

private let cardWidth: CGFloat = 360
private let barWidth: CGFloat = 3
private let barGap: CGFloat = 2
private let waveHeight: CGFloat = 32
private let smallestBar: CGFloat = 2
private let loudest: CGFloat = 1024
private let speeds: [Float] = [1, 1.5, 2]

struct AudioCard: View {
    let audio: Audio
    @Environment(\.chatActions) private var actions
    @State private var speed: Float = 1
    @State private var waiting = false

    var body: some View {
        let player = actions?.player
        let current = player?.playback.flatMap { $0.key == audio.media.key ? $0 : nil }
        HStack(spacing: 0) {
            IconButton(current?.playing == true ? Icons.pause : Icons.play, current?.playing == true ? "Pause" : "Play") {
                if current == nil { start() } else { player?.toggle() }
            }
            VStack(alignment: .leading, spacing: 0) {
                if !audio.voice { Line(audio.name).padding(.top, Sizes.gap / 2) }
                if audio.voice, let waveform = audio.waveform, !waveform.isEmpty {
                    Waveform(levels: waveform, playback: current) { player?.seek($0) }
                } else if let current, let duration = current.durationMs, duration > 0 {
                    KithSlider(
                        value: Double(current.positionMs) / Double(duration),
                        label: "Position"
                    ) { player?.seek(Int64($0 * Double(duration))) }
                }
                Line(timeText(current), style: .small).padding(.bottom, Sizes.gap / 2)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if audio.voice {
                Line(speed.truncatingRemainder(dividingBy: 1) == 0 ? "\(Int(speed))x" : "\(speed)x", style: .label)
                    .frame(minWidth: Sizes.row, minHeight: Sizes.row)
                    .pressable {
                        let index = speeds.firstIndex(of: speed) ?? 0
                        speed = speeds[(index + 1) % speeds.count]
                        player?.setSpeed(speed)
                    }
                    .accessibilityLabel("Change the speed")
            } else {
                IconButton(Icons.download, "Save \(audio.name)") {
                    actions?.useFile(audio.media, audio.name, .save)
                }
            }
        }
        .frame(maxWidth: cardWidth)
        .background(Palette.field, in: Shapes.small)
        .padding(.top, Sizes.gap / 2)
        .onChange(of: actions?.files.opened(audio.media.key)) { _, url in
            if waiting, let url {
                waiting = false
                player?.setSpeed(speed)
                player?.play(audio.media.key, url)
            }
        }
    }

    private func start() {
        guard let actions else { return }
        if let url = actions.files.opened(audio.media.key) {
            actions.player.setSpeed(speed)
            actions.player.play(audio.media.key, url)
        } else {
            waiting = true
            actions.useFile(audio.media, audio.name, .play)
        }
    }

    private func timeText(_ playback: Playback?) -> String {
        let length = playback?.durationMs.map { UInt64(max($0, 0)) } ?? audio.durationMs
        if playback?.failed == true { return "Kith can't play this file." }
        if let playback {
            return durationLabel(UInt64(max(playback.positionMs, 0))) + " / " + durationLabel(length)
        }
        if audio.voice { return durationLabel(length) }
        return [durationLabel(length), sizeLabel(audio.size)].filter { !$0.isEmpty }.joined(separator: ", ")
    }
}

private struct Waveform: View {
    let levels: [UInt16]
    let playback: Playback?
    let onSeek: (Int64) -> Void

    var body: some View {
        let length = playback?.durationMs ?? 0
        let played = length > 0 ? CGFloat(playback?.positionMs ?? 0) / CGFloat(length) : 0
        Canvas { context, size in
            let step = barWidth + barGap
            let count = max(Int(size.width / step), 1)
            for index in 0..<count {
                let level = CGFloat(levels[index * levels.count / count]) / loudest
                let height = max(min(max(level, 0), 1) * size.height, smallestBar)
                let done = CGFloat(index) / CGFloat(count) < played
                let bar = CGRect(x: CGFloat(index) * step, y: (size.height - height) / 2, width: barWidth, height: height)
                context.fill(
                    Path(roundedRect: bar, cornerRadius: barWidth / 2),
                    with: .color(done ? Palette.text : Palette.dim)
                )
            }
        }
        .frame(height: waveHeight)
        .padding(.top, Sizes.gap / 2)
        .contentShape(Rectangle())
        .onTapGesture { location in
            guard length > 0 else { return }
            onSeek(Int64(location.x / max(1, waveWidth) * CGFloat(length)))
        }
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { waveWidth = $0 }
        .accessibilityHidden(true)
    }

    @State private var waveWidth: CGFloat = 1
}
