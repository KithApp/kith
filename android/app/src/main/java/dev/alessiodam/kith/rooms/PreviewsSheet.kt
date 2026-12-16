package dev.alessiodam.kith.rooms

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.core.MediaPreviewCommand
import dev.alessiodam.kith.core.RoomMediaPreviews
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Sheet

@Composable
fun PreviewsSheet(state: AppState, shown: Overlay.Previews, onClosed: () -> Unit) {
    val current = state.mediaPreviews.rooms[shown.id] ?: RoomMediaPreviews.LIKE_OTHERS
    Sheet(onClosed, title = "Pictures and videos") { sheet ->
        RoomMediaPreviews.entries.forEach { choice ->
            val (icon, label) = when (choice) {
                RoomMediaPreviews.LIKE_OTHERS -> Icons.Image to "Like my other rooms"
                RoomMediaPreviews.SHOW -> Icons.Eye to "Show"
                RoomMediaPreviews.HIDE -> Icons.EyeOff to "Don't show"
            }
            ListRow(
                label,
                onClick = {
                    sheet.close {
                        state.client.mediaPreviews(MediaPreviewCommand.SetRoom(shown.id, choice))
                    }
                },
                leading = { Glyph(icon) },
            ) {
                if (choice == current) Glyph(Icons.Check, label = "On")
            }
        }
    }
}
