package dev.alessiodam.kith.compose

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.Poll
import dev.alessiodam.kith.core.PollCommand
import dev.alessiodam.kith.login.Labeled
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Prompt
import dev.alessiodam.kith.ui.SwitchRow

private const val MIN_ANSWERS = 2
private const val MAX_ANSWERS = 20

@Composable
fun PollPrompt(
    question: String,
    edited: Pair<MessageId, Poll>?,
    onSend: (PollCommand) -> Unit,
    onClose: () -> Unit,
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
    val filled = answers.map { it.trimmed() }.filter { it.isNotEmpty() }
    Prompt(
        if (edited == null) "Create a poll" else "Edit the poll",
        if (edited == null) "Create poll" else "Save",
        {
            val text = asked.trimmed()
            onSend(
                if (edited == null) {
                    val choices = if (several) filled.size.toUInt() else 1u
                    PollCommand.Create(text, filled, choices, hidden)
                } else {
                    PollCommand.Edit(edited.first, text, filled)
                },
            )
            onClose()
        },
        onClose,
        hint = if (edited == null) {
            "Everyone in the room can vote and change their vote until you end the poll."
        } else {
            "Votes that are already in can get lost when you change the answers."
        },
        enabled = asked.trimmed().isNotEmpty() && filled.size >= MIN_ANSWERS,
    ) {
        Labeled("Question") { Field(asked, "What do you want to ask?") }
        Labeled("Answers") {
            answers.forEachIndexed { index, answer ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Field(answer, "Answer ${index + 1}", Modifier.weight(1f))
                    if (answers.size > MIN_ANSWERS) {
                        IconButton(
                            Icons.Close,
                            "Remove answer ${index + 1}",
                            { answers.removeAt(index) },
                        )
                    }
                }
            }
        }
        if (answers.size < MAX_ANSWERS) {
            Button("Add answer", { answers.add(TextFieldState()) }, icon = Icons.Add)
        }
        if (edited == null) {
            SwitchRow("People can choose several answers", several, { several = it })
            SwitchRow("Hide the results until the poll ends", hidden, { hidden = it })
        }
    }
}
