package dev.alessiodam.kith.settings

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.core.MediaPreviewCommand
import dev.alessiodam.kith.core.MediaPreviews
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.RadioRow
import dev.alessiodam.kith.ui.SwitchRow

@Composable
fun MediaPreviewRows(state: AppState) {
    val now = state.mediaPreviews
    ListRow(
        "Show pictures and videos",
        detail = "Hidden ones are only loaded when you choose to see them.",
    )
    MediaPreviews.entries.forEach { choice ->
        val label = when (choice) {
            MediaPreviews.EVERYWHERE -> "In all rooms"
            MediaPreviews.PRIVATE_ROOMS -> "Only in private rooms"
            MediaPreviews.NEVER -> "Never"
        }
        RadioRow(
            label,
            now.media == choice,
            { state.client.mediaPreviews(MediaPreviewCommand.SetMedia(choice)) },
        )
    }
    SwitchRow(
        "Show pictures of invites",
        now.invitePictures,
        { state.client.mediaPreviews(MediaPreviewCommand.SetInvitePictures(it)) },
        detail = "The picture of the room or of the person who invites you.",
    )
}
