import AVFoundation
import KithCore
import SwiftUI

private let sampleRate = 48_000
private let bitRate = 32_000
private let levelInterval = Duration.milliseconds(100)
private let longestMs: Int64 = 30 * 60 * 1000
private let waveformPoints = 64

struct VoiceClip {
    let audio: Data
    let details: MediaDetails
}

func waveform(_ levels: [Float], points: Int = waveformPoints) -> [Float] {
    let count = min(points, levels.count)
    guard count > 0 else { return [] }
    let buckets = (0..<count).map { bucket in
        let start = bucket * levels.count / count
        let end = max((bucket + 1) * levels.count / count, start + 1)
        return levels[start..<end].max() ?? 0
    }
    guard let loudest = buckets.max(), loudest > 0 else { return buckets }
    return buckets.map { $0 / loudest }
}

@MainActor @Observable
final class VoiceRecorder {
    private(set) var elapsedMs: Int64 = 0
    @ObservationIgnored private let recorder: AVAudioRecorder
    @ObservationIgnored private let file: URL
    @ObservationIgnored private var levels: [Float] = []
    @ObservationIgnored private var measuring: Task<Void, Never>?

    private init(_ recorder: AVAudioRecorder, _ file: URL) {
        self.recorder = recorder
        self.file = file
        measure()
    }

    static func start() -> VoiceRecorder? {
        let session = AVAudioSession.sharedInstance()
        do {
            try session.setCategory(.playAndRecord, mode: .default, options: [.defaultToSpeaker, .allowBluetoothHFP])
            try session.setActive(true)
        } catch {
            return nil
        }
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("voice", isDirectory: true)
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let file = folder.appendingPathComponent("voice-\(UUID().uuidString).m4a")
        let settings: [String: Any] = [
            AVFormatIDKey: kAudioFormatMPEG4AAC,
            AVSampleRateKey: sampleRate,
            AVNumberOfChannelsKey: 1,
            AVEncoderBitRateKey: bitRate,
        ]
        guard let recorder = try? AVAudioRecorder(url: file, settings: settings) else { return nil }
        recorder.isMeteringEnabled = true
        guard recorder.record() else { return nil }
        return VoiceRecorder(recorder, file)
    }

    func pause() {
        guard recorder.isRecording else { return }
        recorder.pause()
        measuring?.cancel()
    }

    func resume() {
        guard !recorder.isRecording, elapsedMs < longestMs else { return }
        recorder.record()
        measure()
    }

    func finish() -> VoiceClip? {
        let duration = UInt64(max(Int64(recorder.currentTime * 1000), elapsedMs))
        measuring?.cancel()
        recorder.stop()
        defer { try? FileManager.default.removeItem(at: file) }
        guard let audio = try? Data(contentsOf: file), !audio.isEmpty else { return nil }
        return VoiceClip(audio: audio, details: .voice(durationMs: duration, waveform: waveform(levels)))
    }

    func discard() {
        measuring?.cancel()
        recorder.stop()
        recorder.deleteRecording()
    }

    private func measure() {
        measuring?.cancel()
        measuring = Task {
            while !Task.isCancelled {
                try? await Task.sleep(for: levelInterval)
                recorder.updateMeters()
                levels.append(pow(10, recorder.peakPower(forChannel: 0) / 20))
                elapsedMs = Int64(recorder.currentTime * 1000)
                if elapsedMs >= longestMs { pause() }
            }
        }
    }
}

struct VoiceBar: View {
    let recorder: VoiceRecorder
    let onDiscard: () -> Void
    let onSend: () -> Void
    @State private var paused = false
    private let dotSize: CGFloat = 10

    var body: some View {
        HStack(spacing: 0) {
            IconButton(Icons.delete, "Discard the recording", color: Palette.error, onClick: onDiscard)
            Circle()
                .fill(paused ? Palette.dim : Palette.error)
                .frame(width: dotSize, height: dotSize)
                .padding(.horizontal, Sizes.gap)
            Line((paused ? "Paused " : "Recording ") + durationLabel(UInt64(max(recorder.elapsedMs, 0))))
                .frame(maxWidth: .infinity, alignment: .leading)
            IconButton(paused ? Icons.microphone : Icons.pause, paused ? "Go on recording" : "Pause") {
                if paused { recorder.resume() } else { recorder.pause() }
                paused.toggle()
            }
            IconButton(Icons.send, "Send", color: Palette.textBright, onClick: onSend)
        }
        .background(Palette.field, in: Shapes.panel)
        .padding(.horizontal, Sizes.gap)
        .padding(.bottom, Sizes.gap)
    }
}

@MainActor
func startRecording(_ composer: ComposerModel, _ toasts: Toasts) {
    let start = {
        if let recorder = VoiceRecorder.start() {
            composer.recorder = recorder
        } else {
            toasts.error("Couldn't open the microphone. Another app may be using it.")
        }
    }
    switch AVAudioApplication.shared.recordPermission {
    case .granted: start()
    case .undetermined:
        AVAudioApplication.requestRecordPermission { allowed in
            Task { @MainActor in
                if allowed { start() } else { toasts.error("Kith is not allowed to use the microphone.") }
            }
        }
    default: toasts.error("Kith is not allowed to use the microphone.")
    }
}
