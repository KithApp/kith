import AVFoundation
import SwiftUI

struct Playback: Equatable {
    let key: String
    var playing = false
    var positionMs: Int64 = 0
    var durationMs: Int64?
    var failed = false
}

@MainActor @Observable
final class ClipPlayer {
    private static let interval = CMTime(value: 1, timescale: 10)
    private(set) var playback: Playback?
    @ObservationIgnored private let player = AVPlayer()
    @ObservationIgnored private var watcher: Any?
    @ObservationIgnored private var ended: NSObjectProtocol?
    @ObservationIgnored private var status: NSKeyValueObservation?
    @ObservationIgnored private var speed: Float = 1

    func play(_ key: String, _ url: URL) {
        stop()
        try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .default)
        try? AVAudioSession.sharedInstance().setActive(true)
        let item = AVPlayerItem(url: url)
        playback = Playback(key: key)
        player.replaceCurrentItem(with: item)
        status = item.observe(\.status) { [weak self] item, _ in
            Task { @MainActor in self?.statusChanged(item) }
        }
        watcher = player.addPeriodicTimeObserver(forInterval: Self.interval, queue: .main) { [weak self] time in
            MainActor.assumeIsolated { self?.moved(time) }
        }
        ended = NotificationCenter.default.addObserver(
            forName: .AVPlayerItemDidPlayToEndTime, object: item, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.playback?.playing = false }
        }
        player.playImmediately(atRate: speed)
        playback?.playing = true
    }

    func toggle() {
        guard var current = playback else { return }
        if current.playing {
            player.pause()
            current.playing = false
        } else {
            if let duration = current.durationMs, current.positionMs >= duration { seek(0) }
            player.playImmediately(atRate: speed)
            current.playing = true
        }
        playback?.playing = current.playing
    }

    func seek(_ positionMs: Int64) {
        player.seek(to: CMTime(value: positionMs, timescale: 1000))
        playback?.positionMs = positionMs
    }

    func setSpeed(_ value: Float) {
        speed = value
        if playback?.playing == true { player.rate = value }
    }

    func stop() {
        player.pause()
        player.replaceCurrentItem(with: nil)
        if let watcher { player.removeTimeObserver(watcher) }
        if let ended { NotificationCenter.default.removeObserver(ended) }
        watcher = nil
        ended = nil
        status = nil
        playback = nil
    }

    private func moved(_ time: CMTime) {
        guard playback != nil, time.isNumeric else { return }
        playback?.positionMs = Int64(time.seconds * 1000)
        if let duration = player.currentItem?.duration, duration.isNumeric {
            playback?.durationMs = Int64(duration.seconds * 1000)
        }
    }

    private func statusChanged(_ item: AVPlayerItem) {
        if item.status == .failed {
            playback?.failed = true
            playback?.playing = false
        }
    }
}
