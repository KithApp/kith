package dev.alessiodam.kith.device.notifications

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.media.AudioAttributes
import android.media.RingtoneManager

const val MESSAGES = "messages"
const val INCOMING_CALLS = "incoming-calls"
const val CALLS_IN_APP = "calls-in-app"
const val RUNNING_CALL = "running-call"
const val TRANSFERS = "transfers"
private val RingPattern = longArrayOf(0, 800, 1200)

fun createChannels(context: Context) {
    val messages = NotificationChannel(
        MESSAGES,
        "Messages",
        NotificationManager.IMPORTANCE_HIGH,
    )
    val incoming = ringing(INCOMING_CALLS, "Incoming calls", NotificationManager.IMPORTANCE_HIGH)
    val inApp = ringing(
        CALLS_IN_APP,
        "Incoming calls while Kith is open",
        NotificationManager.IMPORTANCE_DEFAULT,
    )
    val running = NotificationChannel(
        RUNNING_CALL,
        "Running call",
        NotificationManager.IMPORTANCE_LOW,
    )
    val transfers = NotificationChannel(
        TRANSFERS,
        "File transfers",
        NotificationManager.IMPORTANCE_LOW,
    )
    context.getSystemService(NotificationManager::class.java)
        .createNotificationChannels(listOf(messages, incoming, inApp, running, transfers))
}

private fun ringing(id: String, name: String, importance: Int) =
    NotificationChannel(id, name, importance).apply {
        val ringtone = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
        setSound(ringtone, attributes)
        vibrationPattern = RingPattern
    }
