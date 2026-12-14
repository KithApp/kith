package dev.alessiodam.kith

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import dev.alessiodam.kith.calls.CallBar
import dev.alessiodam.kith.calls.CallScreen
import dev.alessiodam.kith.calls.IncomingCard
import dev.alessiodam.kith.calls.LocalCall
import dev.alessiodam.kith.core.ServerSupport
import dev.alessiodam.kith.device.DeviceEvents
import dev.alessiodam.kith.login.AskForNetwork
import dev.alessiodam.kith.login.AuthDialog
import dev.alessiodam.kith.login.AuthPage
import dev.alessiodam.kith.login.LockedAccountScreen
import dev.alessiodam.kith.login.LoginScreen
import dev.alessiodam.kith.login.PageIntro
import dev.alessiodam.kith.login.UnlockScreen
import dev.alessiodam.kith.security.QrLoginPrompt
import dev.alessiodam.kith.security.VerificationPrompt
import dev.alessiodam.kith.settings.RecoveryKeyPrompt
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.LocalAvatars
import dev.alessiodam.kith.state.LocalBlocks
import dev.alessiodam.kith.state.LocalEmojiImages
import dev.alessiodam.kith.state.LocalPeople
import dev.alessiodam.kith.state.LocalPictures
import dev.alessiodam.kith.state.LocalPreferences
import dev.alessiodam.kith.state.LocalPreviews
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.Screen
import dev.alessiodam.kith.state.openLink
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.ui.ToastHost

@Composable
fun AppScreen(state: AppState?, device: DeviceEvents?, problem: String?) {
    Box(
        Modifier
            .fillMaxSize()
            .background(Palette.Background),
    ) {
        if (problem != null) {
            AuthPage { PageIntro("Kith couldn't start", problem) }
        }
        if (state != null) {
            val links = remember(state) {
                object : UriHandler {
                    override fun openUri(uri: String) = state.openLink(uri)
                }
            }
            CompositionLocalProvider(
                LocalAvatars provides state.avatars,
                LocalPictures provides state.pictures,
                LocalEmojiImages provides state.emoji.images,
                LocalPreviews provides state.previews,
                LocalPreferences provides state.preferences,
                LocalPeople provides state.people,
                LocalUriHandler provides links,
                LocalCall provides state.call,
                LocalBlocks provides state.blocks,
            ) {
                Shown(state, device)
                val settings = state.settings
                settings.recoveryKey?.let { RecoveryKeyPrompt(state, it) }
                settings.verification?.let { VerificationPrompt(state, it) }
                settings.qr?.let { QrLoginPrompt(state, it, state.screen is Screen.Login) }
                state.auth?.let { AuthDialog(it, state::answerAuth) }
            }
            ToastHost(
                state.toasts,
                Modifier
                    .align(Alignment.BottomCenter)
                    .navigationBarsPadding()
                    .imePadding(),
            )
        }
    }
}

@Composable
private fun Shown(state: AppState, device: DeviceEvents?) {
    when (val screen = state.screen) {
        Screen.Starting -> Unit
        is Screen.Login -> {
            LoginScreen(
                screen.state,
                onScan = { state.overlay = Overlay.ScanToLogIn },
                onBack = if (state.canGoBack) state::goBack else null,
            )
            Overlays(state)
        }
        is Screen.Unlock -> UnlockScreen(state.client, screen.refusals)
        is Screen.Chats -> if (state.locked) {
            LockedAccountScreen(contactLines(state.support), state.client::logout)
        } else {
            val calling = state.call.state != null
            val full = calling && (state.call.open || state.call.small)
            Column(Modifier.fillMaxSize()) {
                val bar = calling && !full
                if (bar) {
                    CallBar(state)
                }
                Box(
                    if (bar) {
                        Modifier.consumeWindowInsets(WindowInsets.statusBars)
                    } else {
                        Modifier
                    },
                ) { ChatsScreen(state) }
            }
            Overlays(state)
            if (full && device != null) {
                CallScreen(state, device.calls)
            }
            device?.let { IncomingCard(state, it) }
            AskToNotify(state)
            AskForNetwork(state)
        }
    }
}

fun contactLines(support: ServerSupport?): List<String> {
    val people = support?.contacts.orEmpty().mapNotNull { contact ->
        val address = contact.matrixId ?: contact.email ?: return@mapNotNull null
        val role = when (contact.role.substringAfterLast('.')) {
            "admin" -> "Admin"
            "security" -> "Security"
            else -> "Contact"
        }
        "$role: $address"
    }
    return people + listOfNotNull(support?.page)
}
