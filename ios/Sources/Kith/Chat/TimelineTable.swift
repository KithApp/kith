import KithCore
import SwiftUI
import UIKit

private let loadAhead = 15
private let nearEnd = 3
private let highlightTime = Duration.milliseconds(2500)
private let estimatedRow: CGFloat = 64
private let olderKey = "older"
private let startKey = "start"

@MainActor @Observable
final class TimelineScroll {
    fileprivate(set) var firstVisible = 0
    fileprivate(set) var lastVisible = 0
    fileprivate(set) var dragging = false
    @ObservationIgnored fileprivate weak var table: UITableView?

    func toNewest() {
        guard let table, table.numberOfRows(inSection: 0) > 0 else { return }
        table.scrollToRow(at: IndexPath(row: 0, section: 0), at: .top, animated: false)
    }
}

struct TimelineTable: UIViewRepresentable {
    let state: AppState
    let actions: ChatActions
    let placed: PlacedRows
    let revealed: [String: Set<Int>]
    let expandedRuns: Set<String>
    let histories: [String: EditHistory]
    let highlighted: String?
    let reachedStart: Bool
    let showThread: Bool
    let scroll: TimelineScroll
    let onNearStart: () -> Void
    let onNearEnd: () -> Void
    let onReading: (MessageId?) -> Void

    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeUIView(context: Context) -> UITableView {
        let table = UITableView(frame: .zero, style: .plain)
        table.transform = CGAffineTransform(scaleX: 1, y: -1)
        table.separatorStyle = .none
        table.backgroundColor = .clear
        table.allowsSelection = false
        table.keyboardDismissMode = .interactive
        table.estimatedRowHeight = estimatedRow
        table.rowHeight = UITableView.automaticDimension
        table.selfSizingInvalidation = .enabledIncludingConstraints
        table.contentInset = UIEdgeInsets(top: Sizes.gap, left: 0, bottom: Sizes.gap, right: 0)
        table.register(UITableViewCell.self, forCellReuseIdentifier: "row")
        table.delegate = context.coordinator
        context.coordinator.attach(table)
        scroll.table = table
        return table
    }

    func updateUIView(_ table: UITableView, context: Context) {
        context.coordinator.update(self)
    }

    final class Coordinator: NSObject, UITableViewDelegate {
        private var shown: TimelineTable?
        private var source: UITableViewDiffableDataSource<Int, String>?
        private var byKey: [String: ChatRow] = [:]
        private var newestFirst: [ChatRow] = []
        private var keys: [String] = []

        func attach(_ table: UITableView) {
            source = UITableViewDiffableDataSource(tableView: table) { [weak self] table, path, key in
                let cell = table.dequeueReusableCell(withIdentifier: "row", for: path)
                cell.backgroundColor = .clear
                if let self, let shown = self.shown {
                    MainActor.assumeIsolated {
                        cell.contentConfiguration = UIHostingConfiguration {
                            self.content(key, path.row, shown)
                        }
                        .margins(.all, 0)
                        .minSize(height: 0)
                    }
                }
                return cell
            }
            source?.defaultRowAnimation = .none
        }

        @MainActor
        func update(_ next: TimelineTable) {
            let before = shown
            shown = next
            let fresh = Array(next.placed.rows.reversed())
            var changed: [String] = []
            var nextByKey: [String: ChatRow] = [:]
            for row in fresh {
                nextByKey[row.key] = row
                if let old = byKey[row.key], old != row { changed.append(row.key) }
            }
            let last = next.reachedStart ? (next.placed.first.isEmpty ? [] : [startKey]) : [olderKey]
            let nextKeys = fresh.map(\.key) + last
            if let before { changed += touched(before, next, fresh) }
            newestFirst = fresh
            byKey = nextByKey
            guard let source else { return }
            let sameOrder = nextKeys == keys
            keys = nextKeys
            var snapshot = sameOrder ? source.snapshot() : NSDiffableDataSourceSnapshot<Int, String>()
            if !sameOrder {
                snapshot.appendSections([0])
                snapshot.appendItems(nextKeys)
            }
            let present = Set(snapshot.itemIdentifiers)
            let refresh = changed.filter(present.contains)
            if !refresh.isEmpty { snapshot.reconfigureItems(refresh) }
            guard !sameOrder || !refresh.isEmpty, let table = next.scroll.table else { return }
            let anchor = sameOrder ? nil : self.anchor(table)
            source.apply(snapshot, animatingDifferences: false)
            if let anchor { restore(anchor, table) }
            if let target = next.highlighted, let index = nextKeys.firstIndex(of: target), !sameOrder || before?.highlighted != target {
                table.scrollToRow(at: IndexPath(row: index, section: 0), at: .middle, animated: false)
            }
            reportVisible(table)
        }

        @MainActor @ViewBuilder
        private func content(_ key: String, _ index: Int, _ shown: TimelineTable) -> some View {
            Group {
                if key == olderKey {
                    Dots().frame(maxWidth: .infinity, minHeight: Sizes.row)
                } else if key == startKey {
                    transfers(shown.placed.first, shown.state)
                } else if let row = byKey[key] {
                    VStack(alignment: .leading, spacing: 0) {
                        RowView(
                            row: row,
                            index: newestFirst.firstIndex { $0.key == key } ?? index,
                            newestFirst: newestFirst,
                            shown: shown
                        )
                        transfers(shown.placed.below[key] ?? [], shown.state)
                    }
                }
            }
            .scaleEffect(x: 1, y: -1)
            .kithEnvironment(shown.state)
            .environment(\.chatActions, shown.actions)
        }

        private func transfers(_ shown: [Transfer], _ state: AppState) -> some View {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(shown, id: \.id) { TransferRow(state: state, transfer: $0) }
            }
        }

        private func touched(_ before: TimelineTable, _ next: TimelineTable, _ rows: [ChatRow]) -> [String] {
            var keys = Set<String>()
            for key in Set(before.placed.below.keys).union(next.placed.below.keys)
            where before.placed.below[key] != next.placed.below[key] {
                keys.insert(key)
            }
            if before.placed.first != next.placed.first { keys.insert(startKey) }
            for key in Set(before.revealed.keys).union(next.revealed.keys) where before.revealed[key] != next.revealed[key] {
                keys.insert(key)
            }
            let runs = before.expandedRuns.symmetricDifference(next.expandedRuns)
            let histories = Set(before.histories.keys).union(next.histories.keys)
                .filter { before.histories[$0] != next.histories[$0] }
            for case .change(let change) in rows where change.run.map({ runs.contains($0.head) }) == true {
                keys.insert(change.key)
            }
            for case .text(let text) in rows where histories.contains(text.message.id.value) {
                keys.insert(text.key)
            }
            if before.highlighted != next.highlighted {
                [before.highlighted, next.highlighted].compactMap(\.self).forEach { keys.insert($0) }
            }
            return Array(keys)
        }

        private func anchor(_ table: UITableView) -> (String, CGFloat)? {
            guard table.contentOffset.y > Sizes.row,
                  let path = table.indexPathsForVisibleRows?.first,
                  path.row < keys.count
            else { return nil }
            let frame = table.rectForRow(at: path)
            return (keys[path.row], frame.minY - table.contentOffset.y)
        }

        private func restore(_ anchor: (String, CGFloat), _ table: UITableView) {
            guard let index = keys.firstIndex(of: anchor.0) else { return }
            table.layoutIfNeeded()
            let frame = table.rectForRow(at: IndexPath(row: index, section: 0))
            table.contentOffset.y = frame.minY - anchor.1
        }

        @MainActor
        func scrollViewDidScroll(_ scroll: UIScrollView) {
            guard let table = scroll as? UITableView else { return }
            reportVisible(table)
        }

        @MainActor
        func scrollViewWillBeginDragging(_ scroll: UIScrollView) { shown?.scroll.dragging = true }

        @MainActor
        func scrollViewDidEndDragging(_ scroll: UIScrollView, willDecelerate decelerate: Bool) {
            if !decelerate { settled(scroll) }
        }

        @MainActor
        func scrollViewDidEndDecelerating(_ scroll: UIScrollView) { settled(scroll) }

        @MainActor
        private func settled(_ scroll: UIScrollView) {
            guard let shown, let table = scroll as? UITableView else { return }
            shown.scroll.dragging = false
            let first = table.indexPathsForVisibleRows?.map(\.row).min() ?? 0
            shown.onReading(first <= nearEnd ? nil : lastSent(from: first))
        }

        @MainActor
        private func reportVisible(_ table: UITableView) {
            guard let shown else { return }
            let visible = table.indexPathsForVisibleRows?.map(\.row) ?? []
            let first = visible.min() ?? 0
            let last = visible.max() ?? 0
            if shown.scroll.firstVisible != first { shown.scroll.firstVisible = first }
            if shown.scroll.lastVisible != last { shown.scroll.lastVisible = last }
            if !shown.reachedStart, !newestFirst.isEmpty, last >= keys.count - loadAhead { shown.onNearStart() }
            if first < nearEnd { shown.onNearEnd() }
        }

        private func lastSent(from index: Int) -> MessageId? {
            newestFirst.dropFirst(index).lazy.compactMap { $0.text?.message.id }.first { $0.sent }
        }
    }
}

private struct RowView: View {
    let row: ChatRow
    let index: Int
    let newestFirst: [ChatRow]
    let shown: TimelineTable

    var body: some View {
        let blocks = shown.state.blocks
        if let reason = hiddenReason(row, blocks) {
            let older = index + 1 < newestFirst.count ? newestFirst[index + 1] : nil
            if older.flatMap({ hiddenReason($0, blocks) }) == nil {
                HiddenLine(reason: reason) { blocks.show(hiddenRun(newestFirst, index, blocks)) }
            } else {
                Color.clear.frame(height: 0)
            }
        } else {
            VStack(alignment: .leading, spacing: 0) {
                switch row {
                case .day(let day): DayLine(label: day.label)
                case .change(let change):
                    ChangeLine(row: change, expanded: change.run.map { shown.expandedRuns.contains($0.head) } ?? false)
                case .text(let text):
                    if text.unreadStart { NewLine() }
                    MessageItem(
                        row: text,
                        revealed: shown.revealed[text.key] ?? [],
                        highlighted: text.key == shown.highlighted,
                        clock: shown.state.clock,
                        showThread: shown.showThread,
                        history: shown.histories[text.message.id.value]
                    )
                }
            }
        }
    }
}
