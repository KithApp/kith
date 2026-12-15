import KithCore

struct PlacedRows {
    var rows: [ChatRow]
    var below: [String: [Transfer]] = [:]
    var first: [Transfer] = []
}

func placeTransfers(
    _ transfers: [Transfer], in rows: [ChatRow], reachedStart: Bool, atNewest: Bool
) -> PlacedRows {
    var placed = PlacedRows(rows: rows)
    for transfer in transfers {
        guard let index = rows.lastIndex(where: { $0.timestampMs <= transfer.atMs }) else {
            if reachedStart { placed.first.append(transfer) }
            continue
        }
        if index == rows.count - 1, !atNewest { continue }
        placed.below[rows[index].key, default: []].append(transfer)
        if rows.indices.contains(index + 1), case .text(var next) = placed.rows[index + 1], next.start == .same {
            next.start = .group
            placed.rows[index + 1] = .text(next)
        }
    }
    return placed
}

extension RoomSummary {
    var partner: String? { isDirect ? directUser : nil }
}
