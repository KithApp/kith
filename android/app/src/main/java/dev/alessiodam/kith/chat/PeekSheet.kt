package dev.alessiodam.kith.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.PeekAnswer
import dev.alessiodam.kith.core.Problem
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Dots
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet
import dev.alessiodam.kith.ui.Text

@Stable
class PeekModel(
    private val client: ClientInterface,
    val roomId: String,
    private val failed: (Problem) -> Unit,
) {
    var messages by mutableStateOf(emptyList<Message>())
        private set
    var loading by mutableStateOf(false)
        private set
    var older by mutableStateOf<String?>(null)
        private set

    fun load() {
        if (!loading) {
            loading = true
            client.room(RoomCommand.Peek(roomId, older))
        }
    }

    fun handle(answer: PeekAnswer) {
        loading = false
        when (answer) {
            is PeekAnswer.Loaded -> {
                messages = (answer.value.messages + messages).sortedBy { it.timestampMs }
                older = answer.value.older
            }
            is PeekAnswer.Failed -> failed(answer.problem)
        }
    }
}

@Composable
fun PeekSheet(state: AppState, name: String, model: PeekModel, onClosed: () -> Unit) {
    LaunchedEffect(model) { model.load() }
    Sheet(onClosed, title = name) {
        Note("The latest messages. You can read them without joining.")
        if (model.older != null && !model.loading) {
            Button("Older messages", model::load, kind = ButtonKind.Quiet)
        }
        if (model.loading) {
            Dots(Modifier.padding(Sizes.Padding))
        } else if (model.messages.isEmpty()) {
            Note("There are no messages to show.")
        }
        model.messages.forEach { message ->
            Column(Modifier.padding(horizontal = Sizes.FieldPadding, vertical = Sizes.Gap / 2)) {
                Row(horizontalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
                    Line(
                        shownName(message.senderId, message.senderName),
                        Modifier
                            .weight(1f, fill = false)
                            .alignByBaseline(),
                        style = LocalType.current.strong,
                        color = Palette.sender(message.senderId),
                    )
                    Line(
                        state.clock.moment(message.timestampMs),
                        Modifier.alignByBaseline(),
                        style = LocalType.current.small,
                    )
                }
                Text(previewText(message))
            }
        }
    }
}
