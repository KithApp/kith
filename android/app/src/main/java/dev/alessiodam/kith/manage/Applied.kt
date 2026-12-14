package dev.alessiodam.kith.manage

import dev.alessiodam.kith.core.EventLevel
import dev.alessiodam.kith.core.EventLevels
import dev.alessiodam.kith.core.LevelSlot
import dev.alessiodam.kith.core.Permission
import dev.alessiodam.kith.core.Roles
import dev.alessiodam.kith.core.RoomSettings
import dev.alessiodam.kith.core.ServerMember
import dev.alessiodam.kith.core.SettingsUpdate

fun RoomSettings.with(update: SettingsUpdate) = copy(
    name = update.name,
    topic = update.topic,
    access = update.access,
    allowedSpaces = update.allowedSpaces,
    encrypted = update.encrypted,
    history = update.history,
    guests = update.guests ?: guests,
)

fun Roles.with(permission: Permission, level: Long) = copy(
    permissions = permissions.map {
        if (it.permission == permission) it.copy(level = level) else it
    },
)

fun EventLevels.with(slot: LevelSlot, level: Long?): EventLevels = when (slot) {
    LevelSlot.Messages -> copy(messages = level ?: messages)
    LevelSlot.State -> copy(state = level ?: state)
    LevelSlot.Members -> copy(members = level ?: members)
    is LevelSlot.Event -> copy(
        events = events.filter { it.event != slot.value } +
            listOfNotNull(level?.let { EventLevel(slot.value, it) }),
    )
}

fun List<ServerMember>.with(person: ServerMember, level: Long) =
    filter { it.userId != person.userId } +
        listOf(person.copy(powerLevel = level)).filter { level != MEMBER_LEVEL }
