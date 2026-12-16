package dev.alessiodam.kith.chat

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.text.plainText
import dev.alessiodam.kith.compose.CompletionList
import dev.alessiodam.kith.compose.Composer
import dev.alessiodam.kith.compose.ComposerActions
import dev.alessiodam.kith.compose.ComposerTask
import dev.alessiodam.kith.compose.Room
import dev.alessiodam.kith.compose.VoiceBar
import dev.alessiodam.kith.compose.makesRoom
import dev.alessiodam.kith.compose.rememberPickers
import dev.alessiodam.kith.compose.rememberRecording
import dev.alessiodam.kith.core.DraftTarget
import dev.alessiodam.kith.core.Emoji
import dev.alessiodam.kith.core.Image
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.core.MessageCommand
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.NamePair
import dev.alessiodam.kith.core.PollCommand
import dev.alessiodam.kith.core.Reaction
import dev.alessiodam.kith.core.RichText
import dev.alessiodam.kith.media.Thumbnail
import dev.alessiodam.kith.media.Use
import dev.alessiodam.kith.picker.PickerTarget
import dev.alessiodam.kith.picker.insertedText
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.ChatModel
import dev.alessiodam.kith.state.Conversation
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.sendGif
import dev.alessiodam.kith.state.showEdits
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.transfers.Spot
import dev.alessiodam.kith.transfers.TransferRow
import dev.alessiodam.kith.transfers.placeTransfers
import dev.alessiodam.kith.transfers.rememberDirectSend
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.MessageSkeleton
import dev.alessiodam.kith.ui.Text
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first

private const val DRAFT_DELAY_MS = 1_000L
private const val ONLY_TWO = 2uL
private const val FIRST_TRANSFERS = 3

@Composable
fun ConversationView(
    state: AppState,
    chat: ChatModel,
    conversation: Conversation,
    placeholder: String,
    modifier: Modifier = Modifier,
) {
    val actions = remember(conversation) { ModelActions(state, chat, conversation) }
    val composer = conversation.composer
    LaunchedEffect(composer) {
        snapshotFlow { composer.text.text }.collectLatest {
            composer.textChanged()
            delay(DRAFT_DELAY_MS)
            composer.storeDraft()
        }
    }
    LaunchedEffect(composer) {
        snapshotFlow {
            Triple(composer.text.text, composer.text.selection, chat.members.suggestions)
        }.collectLatest { composer.complete() }
    }
    val person = chat.room.directUser.takeIf { conversation.rootId == null }
    val spots by remember(state.transfers, person) {
        derivedStateOf {
            state.transfers.entries.filter { it.transfer.userId == person }
                .map { Spot(it.id, it.transfer.atMs) }
        }
    }
    val atEnd = conversation.focus == null || conversation.reachedEnd
    val placed = remember(conversation.rows, spots, conversation.reachedStart, atEnd) {
        placeTransfers(conversation.rows, spots, conversation.reachedStart, atEnd)
    }
    val list = rememberSaveable(conversation, conversation.loaded, saver = LazyListState.Saver) {
        LazyListState()
    }
    val scope = rememberCoroutineScope()
    val glide = remember(list) { Glide(list, scope) }
    val room = remember(conversation, glide) {
        Room({ conversation.focus == null && glide.atNewest }) {
            snapshotFlow { glide.runs }.first { it }
        }
    }
    val replaced = conversation.rootId == null && chat.room.replacedBy != null
    Column(modifier) {
        Box(Modifier.weight(1f)) {
            val empty = conversation.rootId == null && conversation.reachedStart &&
                conversation.rows.none { it is ChatRow.Text }
            if (empty) {
                Column {
                    RoomStart(state, chat.room, Modifier.weight(1f))
                    placed.above.asReversed().take(FIRST_TRANSFERS).asReversed().forEach { spot ->
                        key(spot.id) { TransferRow(state, spot, null) }
                    }
                    if (placed.above.isNotEmpty()) {
                        Spacer(Modifier.height(Sizes.Gap))
                    }
                }
            } else if (conversation.loaded) {
                CompositionLocalProvider(LocalChatActions provides actions) {
                    key(glide) {
                        TimelineView(
                            glide,
                            placed,
                            conversation.revealed,
                            conversation.expandedRuns,
                            conversation.target,
                            conversation.focus != null,
                            conversation.reachedStart,
                            state.clock,
                            pagesLoaded = conversation.pagesLoaded,
                            sent = composer.sent,
                            inThread = conversation.rootId != null,
                            leftAt = conversation.leftAt,
                            canReply = !replaced,
                        ) { spot, after -> TransferRow(state, spot, after) }
                    }
                }
            } else {
                MessageSkeleton()
            }
        }
        if (conversation.rootId == null) {
            TypingLine(chat.typing)
        }
        composer.completion?.let { CompletionList(it, composer::accept) }
        composer.error?.let {
            Text(
                it,
                Modifier.padding(horizontal = Sizes.Padding, vertical = Sizes.Gap / 2),
                style = LocalType.current.label,
                color = Palette.Error,
            )
        }
        if (replaced) {
            ReplacedBanner(state, chat.room)
            return@Column
        }
        val pickers = rememberPickers(composer.files::add, state.toasts::error)
        val direct = person?.takeIf { chat.room.joinedMembers <= ONLY_TWO }?.let {
            rememberDirectSend(state, it) {
                conversation.toNewest()
                composer.showNewest()
            }
        }
        val record = rememberRecording(composer, state.toasts::error)
        val recorder = composer.recorder
        if (recorder == null) {
            Composer(
                composer.text,
                placeholder,
                taskOf(conversation),
                composer.files,
                ComposerActions(
                    send = composer::send,
                    add = { state.overlay = Overlay.Add(pickers, direct, composer) },
                    emoji = {
                        state.overlay = Overlay.Picker(
                            PickerTarget(
                                { composer.insert(insertedText(it)) },
                                { gif, view ->
                                    state.sendGif(gif, view, chat.room, conversation)
                                },
                                composer::sticker,
                            ),
                        )
                    },
                    record = record,
                    cancelTask = composer::cancelTask,
                ),
                Modifier
                    .navigationBarsPadding()
                    .imePadding(),
                Modifier.makesRoom(room, composer.step),
            )
        } else {
            VoiceBar(
                recorder,
                composer::discardVoice,
                composer::sendVoice,
                Modifier
                    .navigationBarsPadding()
                    .imePadding(),
            )
        }
    }
}

@Composable
private fun TypingLine(people: List<NamePair>) {
    typingText(people.map { shownName(it.id, it.name) })?.let {
        Line(
            it,
            Modifier.padding(horizontal = Sizes.Padding, vertical = Sizes.Gap / 2),
            style = LocalType.current.small,
        )
    }
}

fun typingText(names: List<String>): String? = when (names.size) {
    0 -> null
    1 -> "${names[0]} is typing"
    2 -> "${names[0]} and ${names[1]} are typing"
    else -> "${names[0]} and ${names.size - 1} others are typing"
}

fun plainOf(message: Message): String = when (val body = message.body) {
    is MessageBody.Text -> body.plain
    is MessageBody.Image -> captionText(body.value.caption)
    is MessageBody.Video -> captionText(body.value.caption)
    is MessageBody.Audio -> captionText(body.value.caption)
    is MessageBody.File -> captionText(body.value.caption)
    else -> ""
}

private fun captionText(caption: RichText?) = caption?.let(::plainText).orEmpty()

private fun taskOf(conversation: Conversation): ComposerTask? =
    when (val target = conversation.composer.target) {
        DraftTarget.New -> null
        is DraftTarget.Edit -> ComposerTask(Icons.Edit, "Edit message", "")
        is DraftTarget.Reply -> {
            val message = conversation.message(target.value.value)?.message
            val text = message?.let(::previewText).orEmpty()
            ComposerTask(Icons.Reply, "Reply to ${message?.senderName ?: "a message"}", text)
        }
    }

private class ModelActions(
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
    override fun openPicture(image: Image, from: Thumbnail?) {
        state.overlay = Overlay.Viewer(image, from)
    }

    override fun playVideo(media: MediaRef, name: String) {
        state.overlay = Overlay.Video(media, name)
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
