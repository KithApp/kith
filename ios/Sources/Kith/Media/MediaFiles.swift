import KithCore
import SwiftUI

enum Use { case save, share, open, play }

@MainActor @Observable
final class MediaFiles {
    @ObservationIgnored private let client: Client
    @ObservationIgnored private let toasts: Toasts
    private(set) var loading: [String: Double] = [:]
    private(set) var files: [String: URL] = [:]
    @ObservationIgnored private var waiting: [String: (use: Use, name: String)] = [:]

    init(_ client: Client, _ toasts: Toasts) {
        self.client = client
        self.toasts = toasts
    }

    func opened(_ key: String) -> URL? { files[key] }

    func use(_ media: MediaRef, _ name: String, _ use: Use) {
        if let file = files[media.key] {
            take(file, name, use)
            return
        }
        if waiting.updateValue((use, name), forKey: media.key) == nil {
            loading[media.key] = 0
            client.media(command: .open(value: media))
        }
    }

    func handle(_ event: MediaEvent) {
        switch event {
        case .progress(let key, let received, let total):
            if let total, total > 0, loading[key] != nil {
                loading[key] = min(Double(received) / Double(total), 1)
            }
        case .opened(let key, let path):
            loading[key] = nil
            let file = URL(fileURLWithPath: path)
            files[key] = file
            if let wanted = waiting.removeValue(forKey: key) { take(file, wanted.name, wanted.use) }
        case .failed(let key, let error):
            loading[key] = nil
            if waiting.removeValue(forKey: key) != nil { toasts.error(error.message) }
        case .saved: break
        }
    }

    func close() {
        guard !files.isEmpty else { return }
        for key in files.keys { client.media(command: .close(value: key)) }
        files = [:]
        Task { await forgetShared() }
    }

    private func take(_ file: URL, _ name: String, _ use: Use) {
        switch use {
        case .play: break
        case .save:
            Task {
                switch await saveForUser(file, name) {
                case .done: toasts.info("Saved to your phone.")
                case .cancelled: break
                case .denied:
                    toasts.error("Kith may not add to your photos. Allow it in the Settings app.")
                case .failed:
                    toasts.error("Couldn't save the file. Check the free space of your phone.")
                }
            }
        case .share:
            Task { if !(await share(file, name)) { toasts.error("Couldn't share the file.") } }
        case .open:
            Task {
                if !(await openElsewhere(file, name)) {
                    toasts.error("There is no app on this phone that opens this file.")
                }
            }
        }
    }
}
