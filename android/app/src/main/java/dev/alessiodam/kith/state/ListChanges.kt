package dev.alessiodam.kith.state

import dev.alessiodam.kith.core.RoomChange
import dev.alessiodam.kith.core.RoomSummary
import dev.alessiodam.kith.core.TimelineChange
import dev.alessiodam.kith.core.TimelineItem

fun MutableList<RoomSummary>.apply(change: RoomChange) {
    when (change) {
        is RoomChange.Append -> addAll(change.values)
        RoomChange.Clear -> clear()
        is RoomChange.PushFront -> add(0, change.value)
        is RoomChange.PushBack -> add(change.value)
        RoomChange.PopFront -> removeAt(0)
        RoomChange.PopBack -> removeAt(lastIndex)
        is RoomChange.Insert -> add(change.index.toInt(), change.value)
        is RoomChange.Set -> set(change.index.toInt(), change.value)
        is RoomChange.Remove -> removeAt(change.index.toInt())
        is RoomChange.Truncate -> subList(change.length.toInt(), size).clear()
        is RoomChange.Reset -> {
            clear()
            addAll(change.values)
        }
    }
}

fun <T> MutableList<T>.apply(change: TimelineChange, row: (TimelineItem) -> T) {
    when (change) {
        is TimelineChange.Append -> addAll(change.values.map(row))
        TimelineChange.Clear -> clear()
        is TimelineChange.PushFront -> add(0, row(change.value))
        is TimelineChange.PushBack -> add(row(change.value))
        TimelineChange.PopFront -> removeAt(0)
        TimelineChange.PopBack -> removeAt(lastIndex)
        is TimelineChange.Insert -> add(change.index.toInt(), row(change.value))
        is TimelineChange.Set -> set(change.index.toInt(), row(change.value))
        is TimelineChange.Remove -> removeAt(change.index.toInt())
        is TimelineChange.Truncate -> subList(change.length.toInt(), size).clear()
        is TimelineChange.Reset -> {
            clear()
            addAll(change.values.map(row))
        }
    }
}
