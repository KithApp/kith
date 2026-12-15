import KithCore

extension Array {
    private mutating func within(_ index: UInt32, _ act: (inout [Element], Int) -> Void) {
        let index = Int(index)
        if indices.contains(index) { act(&self, index) }
    }

    mutating func apply(_ change: TimelineChange, _ row: (TimelineItem) -> Element) {
        switch change {
        case .append(let values): append(contentsOf: values.map(row))
        case .clear: removeAll()
        case .pushFront(let value): insert(row(value), at: 0)
        case .pushBack(let value): append(row(value))
        case .popFront: if !isEmpty { removeFirst() }
        case .popBack: _ = popLast()
        case .insert(let index, let value): insert(row(value), at: Swift.min(Int(index), count))
        case .set(let index, let value): within(index) { $0[$1] = row(value) }
        case .remove(let index): within(index) { $0.remove(at: $1) }
        case .truncate(let length): removeLast(Swift.max(count - Int(length), 0))
        case .reset(let values): self = values.map(row)
        }
    }
}

extension Array where Element == RoomSummary {
    mutating func apply(_ change: RoomChange) {
        switch change {
        case .append(let values): append(contentsOf: values)
        case .clear: removeAll()
        case .pushFront(let value): insert(value, at: 0)
        case .pushBack(let value): append(value)
        case .popFront: if !isEmpty { removeFirst() }
        case .popBack: _ = popLast()
        case .insert(let index, let value): insert(value, at: Swift.min(Int(index), count))
        case .set(let index, let value): if indices.contains(Int(index)) { self[Int(index)] = value }
        case .remove(let index): if indices.contains(Int(index)) { remove(at: Int(index)) }
        case .truncate(let length): removeLast(Swift.max(count - Int(length), 0))
        case .reset(let values): self = values
        }
    }
}
