package dev.alessiodam.kith.state

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.chat.localPart
import dev.alessiodam.kith.core.OwnProfile
import dev.alessiodam.kith.core.Presence
import dev.alessiodam.kith.core.ProfileCommand
import dev.alessiodam.kith.core.ProfileEvent
import dev.alessiodam.kith.rooms.OwnPerson

fun AppState.profileEvent(event: ProfileEvent) {
    when (event) {
        is ProfileEvent.Presence ->
            people.presenceChanged(event.value.associate { it.userId to it.presence })
        is ProfileEvent.Own -> {
            people.own = event.value
            rooms.update { it.copy(own = ownPerson(event.value)) }
        }
        is ProfileEvent.OwnStatus -> rooms.update { view ->
            view.copy(
                own = view.own?.copy(presence = event.presence, status = event.status),
            )
        }
        is ProfileEvent.Support -> people.support = event.value
        is ProfileEvent.Saved -> {
            toasts.info("Saved.")
            client.profile(ProfileCommand.LoadOwn)
        }
        is ProfileEvent.Card -> people.cardLoaded(event.value)
        is ProfileEvent.Failed -> failed(event.value)
        else -> Unit
    }
}

fun AppState.nicknamesChanged(nicknames: Map<String, String>) {
    people.nicknames = nicknames
    chat?.let { open ->
        closeRoom()
        openRoom(open.room.id)
    }
}

fun AppState.ownPerson(own: OwnProfile) = OwnPerson(
    own.userId,
    own.name ?: localPart(own.userId),
    own.avatar,
    own.presence,
    own.status,
)
