package dev.alessiodam.kith.rooms

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.core.NotificationCommand
import dev.alessiodam.kith.core.NotificationMode
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.Sheet

private const val HOUR_MS = 3_600_000L

fun notifyIcon(mode: NotificationMode?) = when (mode) {
    null -> Icons.BellOutline
    NotificationMode.ALL_MESSAGES -> Icons.BellRing
    NotificationMode.MENTIONS_AND_KEYWORDS -> Icons.BellBadge
    NotificationMode.MUTE -> Icons.BellOff
}

fun modeLabel(mode: NotificationMode) = when (mode) {
    NotificationMode.ALL_MESSAGES -> "All messages"
    NotificationMode.MENTIONS_AND_KEYWORDS -> "Mentions and keywords"
    NotificationMode.MUTE -> "Mute"
}

@Composable
fun NotifySheet(state: AppState, shown: Overlay.Notify, onClosed: () -> Unit) {
    val rules = state.rules
    val id = shown.id
    val client = state.client
    Sheet(onClosed, title = shown.name) { sheet ->
        Note("Notifications")
        val mode = if (shown.space) rules?.spaces?.get(id) else rules?.rooms?.get(id)
        val set = { choice: NotificationMode? ->
            client.notifications(
                if (shown.space) {
                    NotificationCommand.SetSpace(id, choice)
                } else {
                    NotificationCommand.SetRooms(listOf(id), choice)
                },
            )
        }
        NotificationMode.entries.forEach { choice ->
            RadioRow(modeLabel(choice), mode == choice, { set(choice) })
        }
        RadioRow("Use default", mode == null, { set(null) })
        Divider()
        if (rules?.mutedUntil?.containsKey(id) == true) {
            MenuRow(Icons.BellRing, "Turn back on", {
                sheet.close { client.notifications(NotificationCommand.Unmute(id)) }
            }, detail = rules.mutedUntil[id]?.let { "Muted until ${state.clock.moment(it)}" })
        } else {
            MenuRow(Icons.BellOff, "Mute for 1 hour", {
                val until = (System.currentTimeMillis() + HOUR_MS).toULong()
                sheet.close { client.notifications(NotificationCommand.Mute(id, until)) }
            })
            MenuRow(Icons.BellOff, "Mute until I turn it on", {
                sheet.close { client.notifications(NotificationCommand.Mute(id, null)) }
            })
        }
    }
}
