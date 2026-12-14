package dev.alessiodam.kith.device.calls

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import dev.alessiodam.kith.device.kith

enum class CallAction { HANG_UP, DECLINE, MUTE, UNMUTE }

class CallActions : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = CallAction.entries.firstOrNull { it.name == intent.action } ?: return
        context.kith.withClient { client ->
            when (action) {
                CallAction.HANG_UP -> client.leaveCall()
                CallAction.DECLINE -> client.declineCall()
                CallAction.MUTE -> client.setMuted(true)
                CallAction.UNMUTE -> client.setMuted(false)
            }
        }
    }
}

fun pending(context: Context, action: CallAction): PendingIntent {
    val intent = Intent(context, CallActions::class.java).setAction(action.name)
    return PendingIntent.getBroadcast(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
}
