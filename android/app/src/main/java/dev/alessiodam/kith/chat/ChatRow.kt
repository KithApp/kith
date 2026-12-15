package dev.alessiodam.kith.chat

import androidx.compose.runtime.Immutable
import dev.alessiodam.kith.chat.text.PreparedText
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.SendState
import dev.alessiodam.kith.core.Verb
import dev.alessiodam.kith.theme.Icon

enum class Start { Day, Group, Same }

@Immutable
sealed interface ChatRow {
    val key: String

    data class Day(override val key: String, val label: String) : ChatRow

    data class Text(
        val message: Message,
        override val key: String,
        val time: String,
        val text: PreparedText?,
        val link: String?,
        val start: Start = Start.Group,
        val unreadStart: Boolean = false,
        val readByOthers: Boolean = false,
        val lastOwn: Boolean = false,
    ) : ChatRow {
        val sending get() = message.own && message.state == SendState.SENDING
    }

    data class Change(
        override val key: String,
        val icon: Icon,
        val text: String,
        val time: String,
        val verb: Verb?,
        val subject: String,
        val run: Run? = null,
    ) : ChatRow
}

@Immutable
data class Run(val head: String, val summary: String, val size: Int)
