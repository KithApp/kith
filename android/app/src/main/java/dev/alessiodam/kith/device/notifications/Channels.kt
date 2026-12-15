package dev.alessiodam.kith.device.notifications

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.ContentResolver
import android.content.Context
import android.media.AudioAttributes
import android.net.Uri
import dev.alessiodam.kith.R

const val MESSAGES = "messages"
const val INCOMING_CALLS = "incoming-calls-kith"
const val CALLS_IN_APP = "calls-in-app-kith"
const val RUNNING_CALL = "running-call"
const val TRANSFERS = "transfers"
private val PreviousChannels = listOf("incoming-calls", "calls-in-app")
private val RingPattern = longArrayOf(0, 800, 1200)

fun createChannels(context: Context) {
    val messages = NotificationChannel(
        MESSAGES,
        "Messages",
        NotificationManager.IMPORTANCE_HIGH,
    )
    val ringtone = ringtone(context)
    val incoming = ringing(INCOMING_CALLS, "Incoming calls", NotificationManager.IMPORTANCE_HIGH, ringtone)
    val inApp = ringing(
        CALLS_IN_APP,
        "Incoming calls while Kith is open",
        NotificationManager.IMPORTANCE_DEFAULT,
        ringtone,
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
    val manager = context.getSystemService(NotificationManager::class.java)
    PreviousChannels.forEach(manager::deleteNotificationChannel)
    manager.createNotificationChannels(listOf(messages, incoming, inApp, running, transfers))
}

private fun ringtone(context: Context): Uri = Uri.Builder()
    .scheme(ContentResolver.SCHEME_ANDROID_RESOURCE)
    .authority(context.packageName)
    .appendPath(context.resources.getResourceTypeName(R.raw.ringtone))
    .appendPath(context.resources.getResourceEntryName(R.raw.ringtone))
    .build()

private fun ringing(id: String, name: String, importance: Int, ringtone: Uri) =
    NotificationChannel(id, name, importance).apply {
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
        setSound(ringtone, attributes)
        vibrationPattern = RingPattern
    }
