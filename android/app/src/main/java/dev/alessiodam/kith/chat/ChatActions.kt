package dev.alessiodam.kith.chat

import androidx.compose.runtime.staticCompositionLocalOf
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.Reaction
import dev.alessiodam.kith.core.RoomRights
import dev.alessiodam.kith.media.MediaFiles
import dev.alessiodam.kith.media.Shown
import dev.alessiodam.kith.media.Use

interface ChatActions {
    fun openMenu(row: ChatRow.Text)
    fun reply(id: MessageId)
    fun openProfile(message: Message)
    fun jumpTo(eventId: String)
    fun react(id: MessageId, reaction: Reaction)
    fun showReactions(message: Message)
    fun showEdits(id: MessageId)
    fun retry(id: MessageId)
    fun cancel(id: MessageId)
    fun openThread(rootId: String)
    fun showMedia(id: MessageId, show: Boolean)
    fun openSlides(slides: List<Shown>, at: Int)
    fun useFile(media: MediaRef, name: String, use: Use)
    val files: MediaFiles
    val rights: RoomRights?
    fun vote(id: MessageId, answers: List<String>)
    fun endPoll(id: MessageId)
    fun toggleRun(head: String)
    fun loadOlder()
    fun loadNewer()
    fun toNewest()
    fun landed()
    fun jumpToUnread()
    fun reading(last: MessageId?)
    fun showReaders(row: ChatRow.Text)
    fun copy(text: String)
}

val LocalChatActions = staticCompositionLocalOf<ChatActions> { error("chat actions are provided") }
