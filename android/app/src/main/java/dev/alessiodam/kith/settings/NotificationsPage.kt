package dev.alessiodam.kith.settings

import android.content.Intent
import android.provider.Settings
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.LifecycleResumeEffect
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.NotificationCommand
import dev.alessiodam.kith.core.NotificationMode
import dev.alessiodam.kith.mayNotify
import dev.alessiodam.kith.rooms.modeLabel
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun NotificationsPage(state: AppState, back: () -> Unit) {
    val rules = state.rules
    val client = state.client
    val keyword = rememberTextFieldState()
    val context = LocalContext.current
    var allowed by remember { mutableStateOf(mayNotify(context)) }
    LifecycleResumeEffect(Unit) {
        allowed = mayNotify(context)
        onPauseOrDispose {}
    }
    val set = { direct: Boolean, mode: NotificationMode ->
        client.notifications(NotificationCommand.SetDefault(direct, mode))
    }
    SettingsPage(
        "Notifications",
        "What Kith tells you about, and when.",
        back,
    ) {
        Group("This phone") {
            if (!allowed) {
                ActionRow(
                    "Blocked by your phone",
                    "Allow notifications for Kith, or messages and calls stay silent.",
                    "Allow",
                    {
                        context.startActivity(
                            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                                .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName),
                        )
                    },
                    primary = true,
                )
            }
            Toggle(
                state,
                "Show notifications",
                "For new messages. Calls always ring. Only on this phone.",
                { it.notifications },
                { now, on -> now.copy(notifications = on) },
            )
            if (state.push.available) {
                Toggle(
                    state,
                    "While Kith is closed",
                    "Messages and calls arrive through Google's push service. Google sees room and message IDs, never the text.",
                    { it.push },
                    { now, on -> now.copy(push = on) },
                )
                if (state.push.failed) {
                    Note("Google's push service doesn't answer on this phone. Messages and calls only arrive while Kith is open.")
                }
            } else {
                Note("This build has no push service. Messages and calls only arrive while Kith is open.")
            }
        }
        Note("Everything below syncs with your other apps through your homeserver. Rooms and spaces can change it from their menu.")
        Group("Direct messages") {
            ModeRows(rules?.directDefault) { set(true, it) }
        }
        Group("Rooms") {
            ModeRows(rules?.groupDefault) { set(false, it) }
            SwitchRow(
                "@room",
                rules?.roomMentions != false,
                { client.notifications(NotificationCommand.SetRoomMentions(it)) },
                detail = "When someone mentions everyone in a room.",
            )
        }
        Group("Keywords") {
            val words = rules?.keywords.orEmpty()
            Note("Messages that contain a keyword notify you like a mention.")
            words.forEach { word ->
                ActionRow(
                    word,
                    null,
                    "Remove",
                    { client.notifications(NotificationCommand.RemoveKeyword(word)) },
                )
            }
            val add = {
                if (keyword.trimmed().isNotEmpty()) {
                    client.notifications(NotificationCommand.AddKeyword(keyword.trimmed()))
                    keyword.clearText()
                }
            }
            Field(keyword, "Keyword", onDone = add) { Button("Add", add) }
        }
    }
}

@Composable
private fun ModeRows(current: NotificationMode?, onChoose: (NotificationMode) -> Unit) {
    NotificationMode.entries.forEach { mode ->
        RadioRow(modeLabel(mode), current == mode, { onChoose(mode) })
    }
}
