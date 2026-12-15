package dev.alessiodam.kith.calls

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.RoomSummary
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.Sheet

private const val MOST_FACES = 6

fun AppState.joinCall(roomId: String) {
    if (isInCallElsewhere(rooms.room(roomId), people.userId, call.state?.roomId)) {
        overlay = Overlay.JoinCall(roomId)
    } else {
        client.joinCall(roomId)
    }
}

fun isInCallElsewhere(room: RoomSummary?, userId: String, callHere: String?) =
    room != null && room.id != callHere && room.callMembers.any { it.userId == userId }

@Composable
fun JoinSheet(state: AppState, roomId: String, onClosed: () -> Unit) {
    val own = state.people.userId
    val people = state.rooms.room(roomId)?.callMembers.orEmpty().sortedBy { it.userId == own }
    val device = state.call.elsewhere?.takeIf { it.roomId == roomId }?.device ?: "your other device"
    Sheet(onClosed, title = state.placeName(roomId)) { sheet ->
        Row(
            Modifier.padding(horizontal = Sizes.FieldPadding),
            horizontalArrangement = Arrangement.spacedBy(Sizes.Gap / 2),
        ) {
            people.take(MOST_FACES).forEach { Avatar(it.userId, it.avatar, Sizes.AvatarList) }
        }
        Note(
            "In the call: " + people.joinToString {
                if (it.userId == own) "you" else state.people.name(it.userId, it.name)
            },
            Modifier.padding(bottom = Sizes.Gap),
        )
        MenuRow(
            Icons.Device,
            "Move here",
            { sheet.close { state.client.moveCall(roomId) } },
            detail = "The call moves over from $device.",
        )
        MenuRow(
            Icons.MicrophoneOff,
            "Use both",
            { sheet.close { state.client.joinCallBeside(roomId) } },
            detail = "This device starts with microphone and sound off.",
        )
    }
}
