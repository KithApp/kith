package dev.alessiodam.kith.device

import android.content.Context
import dev.alessiodam.kith.core.ClientInterface
import dev.alessiodam.kith.core.IncomingCall
import dev.alessiodam.kith.state.Avatars
import dev.alessiodam.kith.state.Preferences
import dev.alessiodam.kith.theme.Type
import kotlinx.coroutines.flow.StateFlow

interface KithDevice {
    val type: Type
    val avatars: Avatars?
    val preferences: Preferences
    val incomingCall: StateFlow<IncomingCall?>

    fun withClient(act: (ClientInterface) -> Unit)

    fun mute(on: Boolean)

    fun startScreen()

    suspend fun pushed(roomId: String, eventId: String)

    fun pushRenewed(token: String)
}

val Context.kith get() = applicationContext as KithDevice
