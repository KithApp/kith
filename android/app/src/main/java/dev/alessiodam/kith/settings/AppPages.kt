package dev.alessiodam.kith.settings

import android.provider.Settings
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.picker.TagGroup
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Choices
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.openLink
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun Toggle(
    state: AppState,
    title: String,
    detail: String,
    on: (Choices) -> Boolean,
    set: (Choices, Boolean) -> Choices,
) = SwitchRow(
    title,
    on(state.preferences.now),
    { wanted -> state.change { set(it, wanted) } },
    detail = detail,
)

@Composable
fun PrivacyPage(state: AppState, back: () -> Unit) = SettingsPage(
    "Privacy",
    "Control what other people can see about your activity.",
    back,
) {
    Group("What others see") {
        Toggle(
            state,
            "Send read receipts",
            "Others see how far you have read.",
            { it.readReceipts },
            { now, on -> now.copy(readReceipts = on) },
        )
        Toggle(
            state,
            "Send typing notices",
            "Others see when you are typing.",
            { it.typingNotices },
            { now, on -> now.copy(typingNotices = on) },
        )
    }
    Group("Ignored people") {
        val ignored = state.people.ignored
        if (ignored.isEmpty()) {
            Note("You aren't ignoring anyone. Open the profile of a person to ignore them, and their messages and invites disappear.")
        }
        ignored.forEach { userId ->
            val known = state.directory.ignored.firstOrNull { it.userId == userId }
            ActionRow(
                state.people.name(userId, known?.name ?: userId),
                userId,
                "Stop ignoring",
                { state.client.setIgnored(userId, false) },
            )
        }
    }
    Group("Links") {
        Toggle(
            state,
            "Show link previews and GIFs",
            "GIF links load from the GIF site. Other previews come from your homeserver, so the site does not see you.",
            { it.linkPreviews },
            { now, on -> now.copy(linkPreviews = on) },
        )
        Toggle(
            state,
            "Preview links in encrypted rooms",
            "Your homeserver sees the link when it makes the preview. The rest of the message stays encrypted.",
            { it.encryptedLinkPreviews },
            { now, on -> now.copy(encryptedLinkPreviews = on) },
        )
    }
}

@Composable
fun AppearancePage(state: AppState, back: () -> Unit) = SettingsPage(
    "Appearance",
    "Text follows the font size in the settings of your phone.",
    back,
) {
    Group("Messages") {
        Toggle(
            state,
            "24-hour clock",
            "Show times like 14:05 instead of 2:05 PM.",
            { it.clock24h },
            { now, on -> now.copy(clock24h = on) },
        )
        Toggle(
            state,
            "Compact mode",
            "Less space between message groups.",
            { it.compact },
            { now, on -> now.copy(compact = on) },
        )
        Toggle(
            state,
            "Show avatars",
            "Profile pictures next to messages.",
            { it.showAvatars },
            { now, on -> now.copy(showAvatars = on) },
        )
        Toggle(
            state,
            "Animate GIFs",
            "Play GIFs in the chat. When off they show their first frame.",
            { it.animateGifs },
            { now, on -> now.copy(animateGifs = on) },
        )
    }
    Group("Spaces") {
        Toggle(
            state,
            "Show rooms you have not joined",
            "List every room of a space, dimmed until you join it.",
            { it.showUnjoinedRooms },
            { now, on -> now.copy(showUnjoinedRooms = on) },
        )
        Toggle(
            state,
            "Hide muted rooms",
            "Rooms that never notify you are not in the list.",
            { it.hideMutedRooms },
            { now, on -> now.copy(hideMutedRooms = on) },
        )
    }
}

@Composable
fun GifsPage(state: AppState, back: () -> Unit) {
    val key = rememberTextFieldState()
    SettingsPage(
        "GIFs",
        "Search and send GIFs from Klipy, and keep your own library.",
        back,
    ) {
        Group("Klipy") {
            Note("Needed for Klipy search and trending. Get a free key at partner.klipy.com. It is kept in the key store of your phone.")
            val save = {
                if (key.trimmed().isEmpty()) {
                    state.toasts.error("Paste a Klipy API key first.")
                } else {
                    state.client.setKlipyKey(key.trimmed())
                    key.clearText()
                    state.toasts.info("Klipy key saved.")
                }
            }
            Field(key, "API key", onDone = save) { Button("Save", save) }
            ActionRow(
                "Remove the key",
                "Klipy search stops working until you add a key again. Your GIF library stays.",
                "Remove",
                {
                    state.client.setKlipyKey(null)
                    state.toasts.info("Klipy key removed.")
                },
                danger = true,
            )
        }
        TagGroup(state)
        GifLibraryGroup(state)
    }
}

@Composable
fun AdvancedPage(state: AppState, back: () -> Unit) = SettingsPage(
    "Advanced",
    "Settings you rarely need to change.",
    back,
) {
    AdminGroup(state)
    Group("Updates") {
        SwitchRow(
            "Tell me about new versions",
            state.preferences.now.versionNotices,
            { on -> state.preferences.change { it.copy(versionNotices = on) } },
            "Kith asks GitHub once a day, which sees your IP address.",
        )
    }
    Group("Files") {
        Button("Delete cached files", {
            state.overlay = Overlay.Confirm(
                "Delete cached files?",
                "Delete",
                "Pictures and files load again when you open them. Messages and logins stay.",
            ) { state.clearCache() }
        }, kind = ButtonKind.Quiet)
    }
}
