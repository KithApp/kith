package dev.alessiodam.kith

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.ui.Prompt

fun mayNotify(context: Context) =
    context.getSystemService(NotificationManager::class.java).areNotificationsEnabled()

@Composable
fun AskToNotify(state: AppState) {
    val context = LocalContext.current
    val ask = rememberLauncherForActivityResult(RequestPermission()) {}
    val missing = remember { !mayNotify(context) }
    val view = state.rooms.view
    val free = state.overlay == null && state.auth == null
    val ready = free && !view.loading && view.own != null
    if (!missing || state.preferences.askedToNotify || !ready) {
        return
    }
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
        return
    }
    Prompt(
        "Turn on notifications?",
        "Continue",
        {
            state.preferences.notifyAsked()
            ask.launch(Manifest.permission.POST_NOTIFICATIONS)
        },
        state.preferences::notifyAsked,
        hint = "Kith uses them to tell you about new messages and calls.",
        cancel = "Not now",
    )
}
