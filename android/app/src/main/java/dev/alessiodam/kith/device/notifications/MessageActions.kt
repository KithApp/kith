package dev.alessiodam.kith.device.notifications

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.app.RemoteInput
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.device.kith

private const val ANSWER = "dev.alessiodam.kith.ANSWER"
private const val READ = "dev.alessiodam.kith.READ"
private const val ROOM_SCHEME = "kith-room"

class MessageActions : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val address = intent.data ?: return
        val place = Place(address.schemeSpecificPart, address.fragment)
        val notifications = MessageNotifications(context)
        when (intent.action) {
            ANSWER -> {
                val body = RemoteInput.getResultsFromIntent(intent)?.getCharSequence(BODY)
                    ?.toString()
                    ?.trim()
                    .orEmpty()
                if (body.isEmpty()) return
                context.kith.withClient {
                    it.room(RoomCommand.Answer(place.roomId, place.threadId, body))
                    it.changeMembership(MembershipChange.MarkRead(listOf(place.roomId)))
                }
                notifications.answered(place, body)
            }
            READ -> {
                context.kith.withClient {
                    it.changeMembership(MembershipChange.MarkRead(listOf(place.roomId)))
                }
                notifications.clear(place)
            }
        }
    }

    companion object {
        const val BODY = "body"

        fun answering(context: Context, place: Place): PendingIntent =
            pending(context, ANSWER, place, PendingIntent.FLAG_MUTABLE)

        fun reading(context: Context, place: Place): PendingIntent =
            pending(context, READ, place, PendingIntent.FLAG_IMMUTABLE)

        private fun pending(
            context: Context,
            action: String,
            place: Place,
            mutability: Int,
        ): PendingIntent {
            val intent = Intent(context, MessageActions::class.java)
                .setAction(action)
                .setData(Uri.fromParts(ROOM_SCHEME, place.roomId, place.threadId))
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or mutability
            return PendingIntent.getBroadcast(context, 0, intent, flags)
        }
    }
}
