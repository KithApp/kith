package dev.alessiodam.kith.chat

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.Moderation
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.state.Ask
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Prompt

private class AskText(val title: String, val accept: String, val hint: String)

private fun textOf(ask: Ask) = when (ask) {
    is Ask.Delete -> AskText(
        "Delete this message?",
        "Delete",
        "It is deleted for everyone, and this can't be undone.",
    )
    is Ask.Report -> AskText(
        "Report ${ask.name}?",
        "Report",
        "The report goes to the admins of your homeserver, with the reason you give.",
    )
    is Ask.Moderate -> when (ask.moderation) {
        Moderation.BAN -> AskText(
            "Ban ${ask.name}?",
            "Ban",
            "They can't join again until someone unbans them.",
        )
        else -> AskText(
            "Remove ${ask.name}?",
            "Remove",
            "They can join again if the room is open to them or someone invites them.",
        )
    }
}

@Composable
fun ReasonPrompt(ask: Ask, client: ClientInterface, onClose: () -> Unit) {
    val input = rememberTextFieldState()
    val text = textOf(ask)
    val reason = input.trimmed()
    val needed = ask is Ask.Report
    val accept = {
        if (reason.isNotEmpty() || !needed) {
            val optional = reason.ifEmpty { null }
            when (ask) {
                is Ask.Delete -> client.redact(ask.id, optional)
                is Ask.Report -> client.room(RoomCommand.Report(ask.target, reason))
                is Ask.Moderate -> client.server(
                    ServerCommand.Moderate(ask.roomId, ask.userId, ask.moderation, optional),
                )
            }
            onClose()
        }
    }
    Prompt(
        text.title,
        text.accept,
        accept,
        onClose,
        hint = text.hint,
        danger = true,
        enabled = !needed || reason.isNotEmpty(),
    ) {
        Field(
            input,
            if (needed) "What is wrong?" else "Reason, if you want to give one",
            onDone = accept,
        )
    }
}

@Composable
fun NicknamePrompt(
    name: String,
    nickname: String?,
    onSave: (String?) -> Unit,
    onClose: () -> Unit,
) {
    val input = rememberTextFieldState(nickname.orEmpty())
    val save = {
        onSave(input.trimmed().ifEmpty { null })
        onClose()
    }
    Prompt(
        "Nickname for $name",
        "Save",
        save,
        onClose,
        hint = "Only you see this nickname. It shows instead of their name everywhere and syncs to your other devices.",
    ) {
        Field(input, "Nickname", onDone = save)
        if (nickname != null) {
            Button("Remove nickname", {
                onSave(null)
                onClose()
            })
        }
    }
}

fun TextFieldState.trimmed() = text.toString().trim()
