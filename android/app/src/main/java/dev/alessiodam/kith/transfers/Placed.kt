package dev.alessiodam.kith.transfers

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.key
import dev.alessiodam.kith.chat.ChatRow
import dev.alessiodam.kith.chat.Start

@Immutable
data class Spot(val id: String, val atMs: ULong)

@Immutable
class Placed(
    val rows: List<ChatRow>,
    val below: Map<String, List<Spot>> = emptyMap(),
    val above: List<Spot> = emptyList(),
)

fun placeTransfers(
    rows: List<ChatRow>,
    transfers: List<Spot>,
    reachedStart: Boolean,
    reachedEnd: Boolean,
): Placed {
    if (transfers.isEmpty()) {
        return Placed(rows)
    }
    val messages = rows.filterIsInstance<ChatRow.Text>()
    val below = HashMap<String, MutableList<Spot>>()
    val above = mutableListOf<Spot>()
    val start = rows.getOrNull(rows.indexOfFirst { it is ChatRow.Text } - 1)
    transfers.sortedBy { it.atMs }.forEach { spot ->
        val before = messages.lastOrNull { it.message.timestampMs <= spot.atMs }
        when {
            before == null && !reachedStart -> Unit
            before == null && start == null -> above += spot
            before == null -> below.getOrPut(checkNotNull(start).key, ::mutableListOf) += spot
            reachedEnd || before !== messages.last() ->
                below.getOrPut(before.key, ::mutableListOf) += spot
        }
    }
    val separated = rows.mapIndexed { index, row ->
        val follows = rows.getOrNull(index - 1)?.key in below
        if (follows && row is ChatRow.Text && row.start == Start.Same) row.copy(start = Start.Group) else row
    }
    return Placed(separated, below, above)
}
