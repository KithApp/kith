package dev.alessiodam.kith.compose

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.Poll
import dev.alessiodam.kith.core.PollCommand
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.SheetForm
import dev.alessiodam.kith.ui.SwitchRow

private const val MIN_ANSWERS = 2
private const val MAX_ANSWERS = 20

@Composable
fun PollForm(
    question: String,
    edited: Pair<MessageId, Poll>?,
    onSend: (PollCommand) -> Unit,
    onClosed: () -> Unit,
    back: (() -> Unit)?,
) {
    val poll = edited?.second
    val asked = remember { TextFieldState(poll?.question ?: question) }
    val answers = remember {
        val given = poll?.answers?.map { TextFieldState(it.text) }
        mutableStateListOf<TextFieldState>().apply {
            addAll(given ?: List(MIN_ANSWERS) { TextFieldState() })
        }
    }
    var several by remember { mutableStateOf(false) }
    var hidden by remember { mutableStateOf(false) }
    LaunchedEffect(answers) {
        snapshotFlow { answers.size < MAX_ANSWERS && answers.last().text.isNotEmpty() }
            .collect { grows -> if (grows) answers.add(TextFieldState()) }
    }
    val filled = answers.map { it.trimmed() }.filter { it.isNotEmpty() }
    SheetForm(
        if (edited == null) "Start a poll" else "Edit the poll",
        if (edited == null) "Create poll" else "Save",
        { sheet ->
            val text = asked.trimmed()
            val command = if (edited == null) {
                val choices = if (several) filled.size.toUInt() else 1u
                PollCommand.Create(text, filled, choices, hidden)
            } else {
                PollCommand.Edit(edited.first, text, filled)
            }
            sheet.close { onSend(command) }
        },
        onClosed,
        hint = if (edited == null) {
            "Everyone in the room can vote and change their vote until you end the poll."
        } else {
            "Votes that are already in can get lost when you change the answers."
        },
        enabled = asked.trimmed().isNotEmpty() && filled.size >= MIN_ANSWERS,
        back = back,
    ) {
        Field(asked, "What do you want to ask?")
        Column(verticalArrangement = Arrangement.spacedBy(Sizes.Gap)) {
            answers.forEachIndexed { index, answer ->
                key(answer) {
                    Field(answer, "Answer ${index + 1}") {
                        if (answers.size > MIN_ANSWERS && answer.text.isNotEmpty()) {
                            IconButton(
                                Icons.Close,
                                "Remove answer ${index + 1}",
                                { answers.remove(answer) },
                            )
                        }
                    }
                }
            }
        }
        if (edited == null) {
            SwitchRow("Several answers", several, { several = it })
            SwitchRow("Hide results until it ends", hidden, { hidden = it })
        }
    }
}
