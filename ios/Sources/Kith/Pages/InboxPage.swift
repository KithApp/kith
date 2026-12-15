import KithCore
import SwiftUI

private let loadAhead = 6

@MainActor @Observable
final class InboxModel {
    @ObservationIgnored private let client: Client
    private(set) var entries: [InboxEntry] = []
    private(set) var loading = false
    private(set) var problem: String?
    @ObservationIgnored private var request: UInt64 = 0
    @ObservationIgnored private var next: String?
    @ObservationIgnored private var mentionsOnly = true

    init(_ client: Client) { self.client = client }

    func open(mentions: Bool) {
        mentionsOnly = mentions
        entries = []
        ask(nil)
    }

    func loadMore() {
        if let next, !loading { ask(next) }
    }

    func loaded(_ id: UInt64, _ answer: InboxAnswer) {
        guard id == request else { return }
        loading = false
        switch answer {
        case .loaded(let page):
            entries += page.entries
            next = page.next
            if entries.isEmpty { loadMore() }
        case .failed(let failure): problem = failure.message
        }
    }

    private func ask(_ from: String?) {
        request = nextRequestId()
        loading = true
        problem = nil
        client.loadInbox(request: InboxRequest(id: request, mentionsOnly: mentionsOnly, from: from))
    }
}

struct InboxScreen: View {
    let state: AppState
    let onBack: () -> Void
    @State private var mentions = true

    var body: some View {
        let inbox = state.inbox
        ListPane("Inbox", onBack: onBack, top: {
            ChoiceBar(labels: ["Mentions", "All notifications"], selected: mentions ? 0 : 1) { mentions = $0 == 0 }
                .padding(Sizes.fieldPadding)
        }) {
            ForEach(Array(inbox.entries.enumerated()), id: \.element.key) { index, entry in
                MessageEntry(
                    senderId: entry.senderId,
                    senderName: entry.senderName,
                    avatar: entry.senderAvatar,
                    time: state.clock.moment(entry.timestampMs),
                    text: entry.text,
                    place: entry.roomName,
                    onClick: { open(entry) },
                    below: { EmptyView() },
                    trailing: {
                        if !entry.read { Line("New", style: .small, color: Palette.textBright) }
                    }
                )
                .onAppear {
                    if index >= inbox.entries.count - loadAhead { inbox.loadMore() }
                }
            }
            if inbox.loading {
                Dots().padding(Sizes.padding)
            } else if let problem = inbox.problem {
                Note(problem, color: Palette.error)
            } else if inbox.entries.isEmpty {
                Note(
                    mentions
                        ? "Nobody mentioned you yet. Mentions from all rooms show up here."
                        : "No notifications yet."
                )
            }
        }
        .task(id: mentions) { inbox.open(mentions: mentions) }
    }

    private func open(_ entry: InboxEntry) {
        onBack()
        state.jumpTo(entry.roomId, entry.eventId)
        if let thread = entry.threadId { state.chat?.openThread(thread) }
    }
}

private extension InboxEntry {
    var key: String { roomId + eventId }
}
