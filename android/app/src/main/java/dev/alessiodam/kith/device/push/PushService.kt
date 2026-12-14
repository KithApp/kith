package dev.alessiodam.kith.device.push

import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import dev.alessiodam.kith.device.kith
import kotlinx.coroutines.runBlocking

class PushService : FirebaseMessagingService() {
    override fun onMessageReceived(message: RemoteMessage) {
        val roomId = message.data["room_id"] ?: return
        val eventId = message.data["event_id"] ?: return
        runBlocking { kith.pushed(roomId, eventId) }
    }

    override fun onNewToken(token: String) = kith.pushRenewed(token)
}
