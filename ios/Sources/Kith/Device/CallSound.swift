import AVFoundation
import KithCore
import os

private let sampleRate = 48_000.0
private let chunkFrames = 480
private let speakerChannels = 2
private let wantedBuffer = 4 * chunkFrames
private let maxLatencyMs = 500.0

final class CallSound: @unchecked Sendable {
    private let engine = AVAudioEngine()
    private let ring = SampleRing()
    private var feeder: Thread?
    private var running = OSAllocatedUnfairLock(initialState: false)
    private var pending: [Int16] = []
    private var converter: AVAudioConverter?

    func start(microphone: Bool) {
        guard !running.withLock({ $0 }) else { return }
        running.withLock { $0 = true }
        let output = AVAudioFormat(
            commonFormat: .pcmFormatInt16, sampleRate: sampleRate,
            channels: AVAudioChannelCount(speakerChannels), interleaved: true
        )
        guard let output else { return }
        if microphone { try? engine.inputNode.setVoiceProcessingEnabled(true) }
        let ring = ring
        let source = AVAudioSourceNode(format: output) { _, _, frames, list in
            let buffers = UnsafeMutableAudioBufferListPointer(list)
            guard let target = buffers.first?.mData?.assumingMemoryBound(to: Int16.self) else { return noErr }
            ring.read(into: target, count: Int(frames) * speakerChannels)
            return noErr
        }
        engine.attach(source)
        engine.connect(source, to: engine.mainMixerNode, format: output)
        if microphone { listen() }
        do {
            try engine.start()
        } catch {
            running.withLock { $0 = false }
            return
        }
        let thread = Thread { [weak self] in self?.feed() }
        thread.name = "speaker"
        thread.qualityOfService = .userInteractive
        feeder = thread
        thread.start()
    }

    func stop() {
        running.withLock { $0 = false }
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
        engine.reset()
        for node in engine.attachedNodes where node is AVAudioSourceNode { engine.detach(node) }
        ring.clear()
        feeder = nil
        pending = []
    }

    private func feed() {
        while running.withLock({ $0 }) {
            let buffered = ring.count
            if buffered < wantedBuffer * speakerChannels {
                let latency = Double(buffered / speakerChannels) / sampleRate * 1000 + engine.outputNode.presentationLatency * 1000
                let samples = nextSound(latencyMs: UInt32(min(latency, maxLatencyMs)))
                samples.withUnsafeBytes { ring.write($0.bindMemory(to: Int16.self)) }
            } else {
                Thread.sleep(forTimeInterval: 0.004)
            }
        }
    }

    private func listen() {
        let input = engine.inputNode
        let hardware = input.outputFormat(forBus: 0)
        guard hardware.sampleRate > 0,
              let wanted = AVAudioFormat(commonFormat: .pcmFormatInt16, sampleRate: sampleRate, channels: 1, interleaved: true)
        else { return }
        converter = AVAudioConverter(from: hardware, to: wanted)
        input.installTap(onBus: 0, bufferSize: AVAudioFrameCount(chunkFrames * 4), format: hardware) { [weak self] buffer, _ in
            self?.recorded(buffer, wanted)
        }
    }

    private func recorded(_ buffer: AVAudioPCMBuffer, _ wanted: AVAudioFormat) {
        guard let converter else { return }
        let capacity = AVAudioFrameCount(Double(buffer.frameLength) * sampleRate / buffer.format.sampleRate) + 32
        guard let converted = AVAudioPCMBuffer(pcmFormat: wanted, frameCapacity: capacity) else { return }
        var given = false
        converter.convert(to: converted, error: nil) { _, status in
            if given {
                status.pointee = .noDataNow
                return nil
            }
            given = true
            status.pointee = .haveData
            return buffer
        }
        guard let samples = converted.int16ChannelData?[0] else { return }
        pending.append(contentsOf: UnsafeBufferPointer(start: samples, count: Int(converted.frameLength)))
        let latency = UInt32(min(engine.inputNode.presentationLatency * 1000, maxLatencyMs))
        while pending.count >= chunkFrames {
            let chunk = pending.prefix(chunkFrames).withUnsafeBufferPointer { Data(buffer: $0) }
            pending.removeFirst(chunkFrames)
            KithCore.recorded(samples: chunk, latencyMs: latency)
        }
    }
}

private final class SampleRing: @unchecked Sendable {
    private let capacity = 48_000 * 2
    private var storage: [Int16]
    private var start = 0
    private var filled = 0
    private let lock = OSAllocatedUnfairLock()

    init() { storage = Array(repeating: 0, count: capacity) }

    var count: Int { lock.withLock { filled } }

    func clear() { lock.withLock { start = 0; filled = 0 } }

    func write(_ samples: UnsafeBufferPointer<Int16>) {
        lock.lock()
        defer { lock.unlock() }
        for sample in samples where filled < capacity {
            storage[(start + filled) % capacity] = sample
            filled += 1
        }
    }

    func read(into target: UnsafeMutablePointer<Int16>, count: Int) {
        lock.lock()
        defer { lock.unlock() }
        for index in 0..<count {
            if filled > 0 {
                target[index] = storage[start]
                start = (start + 1) % capacity
                filled -= 1
            } else {
                target[index] = 0
            }
        }
    }
}
