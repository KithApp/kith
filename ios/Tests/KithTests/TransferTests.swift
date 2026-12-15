import KithCore
import Testing
@testable import Kith

private func transfer(_ stage: TransferStage, incoming: Bool, id: String = "1", atMs: UInt64 = 0) -> Transfer {
    Transfer(
        id: id, userId: "@anna:localhost", name: "plan.pdf", size: 10, incoming: incoming, atMs: atMs, stage: stage
    )
}

private func day(_ timestampMs: UInt64) -> ChatRow {
    .day(DayRow(key: "day \(timestampMs)", timestampMs: timestampMs, label: ""))
}

struct TransferTests {
    @Test func aCancelledTransferStaysOnlyWhenItHadStarted() {
        let cancelled = transfer(.cancelled, incoming: true)
        #expect(cancelled.stays(after: .running(done: 5)))
        #expect(cancelled.stays(after: .connecting))
        #expect(!cancelled.stays(after: .offered))
        #expect(!cancelled.stays(after: nil))
    }

    @Test func onlyTheSenderSeesAnExpiredOffer() {
        #expect(transfer(.expired, incoming: false).stays(after: .offered))
        #expect(!transfer(.expired, incoming: true).stays(after: .offered))
    }

    @Test func offersNameThePersonOrTheOtherDevice() {
        let status = { (incoming: Bool, person: String?) in
            transfer(.offered, incoming: incoming).status(person, done: 0, missing: false)
        }
        #expect(status(true, "Anna") == "Wants to send you this file")
        #expect(status(true, nil) == "From your other device")
        #expect(status(false, "Anna") == "Waiting for Anna")
        #expect(status(false, nil) == "Waiting for your other device")
    }

    @Test func aTransferHangsBelowTheLastRowThatIsNotNewer() {
        let rows = [day(100), day(200), day(300)]
        let sent = [50, 200, 250, 900].map { transfer(.connecting, incoming: false, id: "\($0)", atMs: $0) }
        let placed = placeTransfers(sent, in: rows, reachedStart: true, atNewest: true)
        #expect(placed.first.map(\.id) == ["50"])
        #expect(placed.below.mapValues { $0.map(\.id) } == ["day 200": ["200", "250"], "day 300": ["900"]])
    }

    @Test func aTransferOutsideTheLoadedHistoryWaits() {
        let sent = [50, 900].map { transfer(.connecting, incoming: false, id: "\($0)", atMs: $0) }
        let placed = placeTransfers(sent, in: [day(100), day(200)], reachedStart: false, atNewest: false)
        #expect(placed.first.isEmpty && placed.below.isEmpty)
    }

    @Test func aReceivedFileNeverReplacesAnother() {
        let taken: Set<String> = ["plan.pdf", "plan 2.pdf", "notes"]
        #expect(freeName("plan.pdf", taken: taken.contains) == "plan 3.pdf")
        #expect(freeName("notes", taken: taken.contains) == "notes 2")
        #expect(freeName("new.pdf", taken: taken.contains) == "new.pdf")
    }

    @Test func volumesSavedBeforeTheSoundboardStillLoad() {
        #expect(readVolume("false 80 120") == PersonVolume(muted: false, voice: 80, stream: 120, soundboard: 100))
        let volume = PersonVolume(muted: true, voice: 80, stream: 120, soundboard: 30)
        #expect(readVolume(writtenVolume(volume)) == volume)
        #expect(readVolume("false 80 120 loud") == nil)
    }
}
