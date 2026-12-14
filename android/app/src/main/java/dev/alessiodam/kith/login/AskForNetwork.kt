package dev.alessiodam.kith.login

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.ui.Prompt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun AskForNetwork(state: AppState) {
    if (Build.VERSION.SDK_INT < NETWORK_PERMISSION_SINCE) {
        return
    }
    val context = LocalContext.current
    val account = state.settings.accounts.firstOrNull { it.id == state.settings.active }
    var wanted by remember { mutableStateOf(false) }
    var answered by remember { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(RequestPermission()) { allowed ->
        if (allowed) state.client.reconnect()
    }
    LaunchedEffect(account) {
        val missing = context.checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) !=
            PackageManager.PERMISSION_GRANTED
        wanted = missing && account != null &&
            withContext(Dispatchers.IO) { isLocal(hostOf(account.homeserver)) }
    }
    if (!wanted || answered) {
        return
    }
    Prompt(
        "Your homeserver is in your local network",
        "Allow",
        {
            answered = true
            ask.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
        },
        { answered = true },
        hint = "Kith is not allowed to reach your local network, so it can't connect. Android calls this nearby devices.",
        cancel = "Not now",
    )
}
