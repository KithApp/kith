package dev.alessiodam.kith.pages

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.AnnotatedString
import dev.alessiodam.kith.chat.MessageEntry
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.InboxAnswer
import dev.alessiodam.kith.core.InboxEntry
import dev.alessiodam.kith.core.InboxRequest
import dev.alessiodam.kith.members.nextRequestId
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.jumpTo
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Choices
import dev.alessiodam.kith.ui.Dots
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.ListPane
import dev.alessiodam.kith.ui.Note

private const val LOAD_AHEAD = 6

class InboxModel(private val client: ClientInterface) {
    var entries by mutableStateOf(emptyList<InboxEntry>())
        private set
    var loading by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)
        private set
    private var request = 0uL
    private var next: String? = null
    private var mentionsOnly = true

    fun open(mentions: Boolean) {
        mentionsOnly = mentions
        entries = emptyList()
        ask(null)
    }

    fun loadMore() {
        next?.takeIf { !loading }?.let(::ask)
    }

    fun loaded(id: ULong, page: InboxAnswer) {
        if (id != request) {
            return
        }
        loading = false
        when (page) {
            is InboxAnswer.Loaded -> {
                entries = entries + page.value.entries
                next = page.value.next
                if (entries.isEmpty()) {
                    loadMore()
                }
            }
            is InboxAnswer.Failed -> problem = page.problem.message
        }
    }

    private fun ask(from: String?) {
        request = nextRequestId()
        loading = true
        problem = null
        client.loadInbox(InboxRequest(request, mentionsOnly, from))
    }
}

@Composable
fun InboxPage(state: AppState, onBack: () -> Unit) {
    val inbox = state.inbox
    var mentions by remember { mutableStateOf(true) }
    LaunchedEffect(mentions) { inbox.open(mentions) }
    ListPane("Inbox", onBack, top = {
        Choices(
            listOf("Mentions", "All notifications"),
            if (mentions) 0 else 1,
            Modifier.padding(Sizes.FieldPadding),
        ) { mentions = it == 0 }
    }) {
        itemsIndexed(inbox.entries, { _, it -> it.roomId + it.eventId }) { index, entry ->
            if (index >= inbox.entries.size - LOAD_AHEAD) {
                LaunchedEffect(inbox.entries.size) { inbox.loadMore() }
            }
            MessageEntry(
                entry.senderId,
                entry.senderName,
                entry.senderAvatar,
                state.clock.moment(entry.timestampMs),
                AnnotatedString(entry.text),
                {
                    onBack()
                    state.jumpTo(entry.roomId, entry.eventId)
                    entry.threadId?.let { state.chat?.openThread(it) }
                },
                place = entry.roomName,
                trailing = {
                    if (!entry.read) {
                        Line("New", style = LocalType.current.small, color = Palette.TextBright)
                    }
                },
            )
        }
        item("end") {
            val problem = inbox.problem
            when {
                inbox.loading -> Dots(Modifier.padding(Sizes.Padding))
                problem != null -> Note(problem, color = Palette.Error)
                inbox.entries.isEmpty() -> Note(
                    if (mentions) {
                        "Nobody mentioned you yet. Mentions from all rooms show up here."
                    } else {
                        "No notifications yet."
                    },
                )
            }
        }
    }
}
