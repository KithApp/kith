package dev.alessiodam.kith.calls

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalContext
import dev.alessiodam.kith.device.DeviceEvents
import dev.alessiodam.kith.device.calls.callLabel
import dev.alessiodam.kith.mayNotify
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.openRoom
import dev.alessiodam.kith.ui.Prompt

@Composable
fun IncomingCard(state: AppState, device: DeviceEvents) {
    val incoming by device.incomingCall.collectAsState()
    val call = incoming ?: return
    if (mayNotify(LocalContext.current) && !call.silent) {
        return
    }
    val withMicrophone = rememberMicrophone(state)
    Prompt(
        call.name,
        "Answer",
        {
            withMicrophone {
                state.client.answerCall()
                state.openRoom(call.roomId)
            }
        },
        state.client::declineCall,
        hint = callLabel(call),
        cancel = "Decline",
    )
}
