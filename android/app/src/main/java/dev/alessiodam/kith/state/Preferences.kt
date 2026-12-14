package dev.alessiodam.kith.state

import android.content.Context
import android.text.format.DateFormat
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.core.content.edit

private const val ASKED_TO_NOTIFY = "asked_to_notify"
private const val DISMISSED_VERSION = "dismissed_version"

val LocalPreferences = staticCompositionLocalOf<Preferences?> { null }

data class Choices(
    val notifications: Boolean = true,
    val push: Boolean = true,
    val readReceipts: Boolean = true,
    val typingNotices: Boolean = true,
    val clock24h: Boolean = true,
    val compact: Boolean = false,
    val showAvatars: Boolean = true,
    val animateGifs: Boolean = true,
    val showUnjoinedRooms: Boolean = true,
    val hideMutedRooms: Boolean = false,
    val linkPreviews: Boolean = true,
    val encryptedLinkPreviews: Boolean = false,
    val noiseSuppression: Boolean = true,
    val versionNotices: Boolean = true,
    val inputVolume: Int = 100,
    val outputVolume: Int = 100,
)

@Stable
class Preferences(context: Context) {
    private val file = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
    var now by mutableStateOf(load(Choices(clock24h = DateFormat.is24HourFormat(context))))
        private set
    var askedToNotify by mutableStateOf(file.getBoolean(ASKED_TO_NOTIFY, false))
        private set

    fun notifyAsked() {
        askedToNotify = true
        file.edit { putBoolean(ASKED_TO_NOTIFY, true) }
    }

    var dismissedVersion by mutableStateOf(file.getString(DISMISSED_VERSION, null))
        private set

    fun dismissVersion(version: String) {
        dismissedVersion = version
        file.edit { putString(DISMISSED_VERSION, version) }
    }

    fun change(update: (Choices) -> Choices) {
        now = update(now)
        file.edit {
            putBoolean("notifications", now.notifications)
            putBoolean("push", now.push)
            putBoolean("read_receipts", now.readReceipts)
            putBoolean("typing_notices", now.typingNotices)
            putBoolean("clock_24h", now.clock24h)
            putBoolean("compact", now.compact)
            putBoolean("show_avatars", now.showAvatars)
            putBoolean("animate_gifs", now.animateGifs)
            putBoolean("show_unjoined_rooms", now.showUnjoinedRooms)
            putBoolean("hide_muted_rooms", now.hideMutedRooms)
            putBoolean("link_previews", now.linkPreviews)
            putBoolean("encrypted_link_previews", now.encryptedLinkPreviews)
            putBoolean("noise_suppression", now.noiseSuppression)
            putBoolean("version_notices", now.versionNotices)
            putInt("input_volume", now.inputVolume)
            putInt("output_volume", now.outputVolume)
        }
    }

    private fun load(given: Choices) = Choices(
        notifications = file.getBoolean("notifications", given.notifications),
        push = file.getBoolean("push", given.push),
        readReceipts = file.getBoolean("read_receipts", given.readReceipts),
        typingNotices = file.getBoolean("typing_notices", given.typingNotices),
        clock24h = file.getBoolean("clock_24h", given.clock24h),
        compact = file.getBoolean("compact", given.compact),
        showAvatars = file.getBoolean("show_avatars", given.showAvatars),
        animateGifs = file.getBoolean("animate_gifs", given.animateGifs),
        showUnjoinedRooms = file.getBoolean("show_unjoined_rooms", given.showUnjoinedRooms),
        hideMutedRooms = file.getBoolean("hide_muted_rooms", given.hideMutedRooms),
        linkPreviews = file.getBoolean("link_previews", given.linkPreviews),
        encryptedLinkPreviews =
            file.getBoolean("encrypted_link_previews", given.encryptedLinkPreviews),
        noiseSuppression = file.getBoolean("noise_suppression", given.noiseSuppression),
        versionNotices = file.getBoolean("version_notices", given.versionNotices),
        inputVolume = file.getInt("input_volume", given.inputVolume),
        outputVolume = file.getInt("output_volume", given.outputVolume),
    )
}
