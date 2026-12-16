package dev.alessiodam.kith.chat

import androidx.compose.runtime.key
import dev.alessiodam.kith.core.Emoji
import dev.alessiodam.kith.core.MediaPreviewCommand
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageCommand
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.PollCommand
import dev.alessiodam.kith.core.Reaction
import dev.alessiodam.kith.media.Shown
import dev.alessiodam.kith.media.Use
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.ChatModel
import dev.alessiodam.kith.state.Conversation
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.showEdits
import dev.alessiodam.kith.ui.Text

class ModelActions(
    private val state: AppState,
    private val chat: ChatModel,
    private val conversation: Conversation,
) : ChatActions {
    override fun openMenu(row: ChatRow.Text) {
        state.overlay = Overlay.Menu(row, conversation)
    }

    override fun reply(id: MessageId) = conversation.composer.reply(id)

    override fun openProfile(message: Message) =
        state.openProfile(message.senderId, message.senderName, message.senderAvatar)

    override val rights get() = chat.room.rights
    override fun jumpTo(eventId: String) = conversation.jumpTo(eventId)
    override fun react(id: MessageId, reaction: Reaction) =
        state.client.react(id, Emoji(reaction.key, null, reaction.media))

    override fun showReactions(message: Message) {
        state.overlay = Overlay.Reactions(message)
    }

    override fun showEdits(id: MessageId) = state.showEdits(id)
    override fun retry(id: MessageId) = state.client.message(MessageCommand.Retry(id))
    override fun cancel(id: MessageId) = state.client.message(MessageCommand.Cancel(id))
    override fun openThread(rootId: String) = chat.openThread(rootId)
    override fun showMedia(id: MessageId, show: Boolean) =
        state.client.mediaPreviews(MediaPreviewCommand.Show(id, show))

    override fun openSlides(slides: List<Shown>, at: Int) {
        state.overlay = Overlay.Viewer(slides, at)
    }

    override fun useFile(media: MediaRef, name: String, use: Use) =
        state.files.use(media, name, use)

    override val files get() = state.files
    override fun vote(id: MessageId, answers: List<String>) =
        conversation.composer.poll(PollCommand.Vote(id, answers))

    override fun endPoll(id: MessageId) {
        state.overlay = Overlay.EndPoll(id, conversation)
    }

    override fun toggleRun(head: String) = conversation.toggleRun(head)
    override fun loadOlder() = conversation.loadOlder()
    override fun loadNewer() = conversation.loadNewer()
    override fun toNewest() = conversation.toNewest()
    override fun landed() = conversation.landed()
    override fun reading(last: MessageId?) {
        if (conversation.rootId == null && conversation.focus == null) {
            chat.scrolledTo(last)
        }
    }

    override fun jumpToUnread() = conversation.jumpToUnread()
    override fun showReaders(row: ChatRow.Text) {
        state.overlay = Overlay.Readers(readersOf(conversation.rows, row.message.id.value))
    }

    override fun copy(text: String) = state.copy(text)
}
