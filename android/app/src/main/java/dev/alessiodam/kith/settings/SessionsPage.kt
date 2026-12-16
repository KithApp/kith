package dev.alessiodam.kith.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.core.Device
import dev.alessiodam.kith.core.QrLoginCommand
import dev.alessiodam.kith.core.SecurityCommand
import dev.alessiodam.kith.members.ago
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Glyph
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note

@Composable
fun SessionsPage(state: AppState, back: () -> Unit) {
    val model = state.settings
    SettingsPage(
        "Sessions",
        "The devices and apps where you are logged in. Log out the ones you don't know.",
        back,
    ) {
        if (model.qrOffered || state.features.loginCodes) {
            Group("Another device") {
                if (model.qrOffered) {
                    Note("Log in a new device with Kith or Element X. It is logged in and verified in one go.")
                    Row(
                        Modifier.padding(Sizes.FieldPadding),
                        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
                    ) {
                        Button("Show the code", { state.client.qrLogin(QrLoginCommand.ShowCode) })
                        Button("Scan its code", { state.overlay = Overlay.ScanToLink })
                    }
                }
                LoginCodeRows(state)
            }
        }
        Group("Logged in") {
            val devices = model.devices
            when {
                devices == null -> Note("Loading your sessions")
                devices.isEmpty() -> Note("No sessions found.")
                else -> devices.sortedByDescending { it.current }.forEach { Session(state, it) }
            }
        }
    }
}

@Composable
private fun Session(state: AppState, device: Device) {
    var open by remember(device.id) { mutableStateOf(false) }
    val seen = device.lastSeenMs
        ?.let { "last seen " + ago(it.toLong(), System.currentTimeMillis()) }
        ?: "never seen online"
    val address = device.lastSeenIp?.removePrefix("::ffff:")?.let { " from $it" }.orEmpty()
    ListRow(
        if (device.current) "${device.name} (this device)" else device.name,
        detail = "$seen$address, ${device.id}",
        onClick = { open = !open },
        leading = {
            Glyph(
                if (device.verified) Icons.ShieldCheck else Icons.ShieldAlert,
                color = if (device.verified) Palette.TextSecondary else Palette.Error,
                label = if (device.verified) "Verified" else "Not verified",
            )
        },
    )
    if (!open) {
        return
    }
    SaveField("Session name", { name ->
        state.client.security(SecurityCommand.RenameDevice(device.id, name))
        state.client.security(SecurityCommand.LoadDevices)
    }, given = device.name)
    Note("People you talk to can see session names, so leave private details out.")
    Row(
        Modifier.padding(horizontal = Sizes.FieldPadding),
        horizontalArrangement = Arrangement.spacedBy(Sizes.Gap),
    ) {
        if (!device.current) {
            if (!device.verified) {
                Button("Verify", {
                    state.client.security(SecurityCommand.VerifyOwnDevice(device.id))
                })
            }
            Button("Log out", {
                state.overlay = Overlay.Confirm(
                    "Log out ${device.name}?",
                    "Log out",
                    "That device needs to log in again to see your messages.",
                    danger = true,
                ) { state.client.security(SecurityCommand.SignOut(device.id, null)) }
            }, kind = ButtonKind.Danger)
        }
    }
}
