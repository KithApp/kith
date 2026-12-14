package dev.alessiodam.kith.manage

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import dev.alessiodam.kith.core.CustomRole
import dev.alessiodam.kith.core.Permission
import dev.alessiodam.kith.core.Roles
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.core.SpaceChange
import dev.alessiodam.kith.core.canSetLevel
import dev.alessiodam.kith.core.canSetPermission
import dev.alessiodam.kith.settings.ActionRow
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SwitchRow

private const val SHOWN_PEOPLE = 12
@Composable
fun RolePage(state: AppState, model: ManageModel, level: Long, back: () -> Unit) {
    val roles = model.roles ?: return
    val title = roles.options().firstOrNull { it.first == level }?.second ?: "Level $level"
    val custom = roles.custom.firstOrNull { it.level == level }
    val save = { next: List<CustomRole> ->
        model.send(ServerCommand.SaveCustomRoles(model.id, next))
    }
    SettingsPage(title, "Power level $level", back) {
        if (custom != null && manages(roles) && level < roles.ownLevel) {
            ActionRow("Role name", null, "Rename", {
                state.overlay = Overlay.Asked(
                    Form(
                        "Rename the role",
                        "Everyone with this role keeps it.",
                        "Save name",
                        listOf(Input("Role name", given = custom.name)),
                    ) { values, _ ->
                        save(
                            roles.custom.map {
                                if (it.level == level) it.copy(name = values[0]) else it
                            },
                        )
                    },
                )
            })
            ActionRow("Delete role", "People keep their power level.", "Delete", {
                save(roles.custom.filter { it.level != level })
                back()
            }, danger = true)
        }
        if (level != MEMBER_LEVEL) {
            PeopleWith(state, model, roles, level)
        }
        model.report?.let { Report(it) { model.report = null } }
        Group("Permissions") {
            model.spreads().forEach { (permission, spread) ->
                PermissionRow(state, model, roles, level, permission, spread)
            }
        }
    }
}

@Composable
private fun PeopleWith(state: AppState, model: ManageModel, roles: Roles, level: Long) {
    val people = model.ranked.filter {
        it.powerLevel == level || level == ADMIN_LEVEL && it.powerLevel > level
    }
    Group("People with this role") {
        if (people.isEmpty()) {
            Note("Nobody yet. Give it to someone under Members.")
        }
        people.take(SHOWN_PEOPLE).forEach { person ->
            val own = person.userId == state.rooms.view.own?.userId
            val removable = canSetLevel(roles, person.powerLevel, own, MEMBER_LEVEL) &&
                (!own || people.size > 1)
            ListRow(
                state.people.name(person.userId, person.name),
                detail = person.userId,
                leading = { Avatar(person.userId, person.avatar, Sizes.AvatarList) },
            ) {
                if (removable) {
                    Button("Remove", {
                        setLevel(state, model, person.userId, MEMBER_LEVEL, own)
                    }, kind = ButtonKind.Quiet)
                }
            }
        }
        if (people.size > SHOWN_PEOPLE) {
            Note("${people.size - SHOWN_PEOPLE} more")
        }
    }
}

fun setLevel(state: AppState, model: ManageModel, userId: String, level: Long, own: Boolean) {
    val apply = {
        if (model.space) {
            askSpace(state, model, SpaceChange.Person(userId, level), model.joinedRooms(state) + 1)
        } else {
            model.setLevel(userId, level)
        }
    }
    if (own) {
        state.overlay = Overlay.Confirm(
            "Lower your own role?",
            "Lower",
            "Only someone with a higher role can give it back to you.",
            danger = true,
            onAccept = apply,
        )
    } else {
        apply()
    }
}

private fun ManageModel.joinedRooms(state: AppState) =
    state.rooms.channelsOf(id).count { state.rooms.room(it.id) != null }

private fun askSpace(state: AppState, model: ManageModel, change: SpaceChange, rooms: Int) {
    model.report = null
    state.launch {
        state.overlay = Overlay.Confirm(
            "Change this in ${if (rooms == 1) "1 room" else "$rooms rooms"}?",
            "Change",
            "It applies to the space and the rooms in it. Rooms where you can't change roles are left out.",
        ) { state.client.server(ServerCommand.ApplyToSpace(model.id, change)) }
    }
}

@Composable
private fun PermissionRow(
    state: AppState,
    model: ManageModel,
    roles: Roles,
    level: Long,
    permission: Permission,
    spread: Spread,
) {
    val on = level >= spread.highest
    val next = if (on) roles.levelAbove(level) else level
    val allowed = next != null && canSetPermission(roles, spread.highest, next)
    val (title, detail) = permissionText(permission, model.space)
    SwitchRow(
        title,
        on,
        {
            if (next != null) {
                if (model.space) {
                    val change = SpaceChange.Permission(permission, next)
                    askSpace(state, model, change, model.roomsWith(permission))
                } else {
                    model.send(ServerCommand.SetPermission(model.id, permission, next))
                }
            }
        },
        detail = if (spread.mixed) "$detail Differs between rooms." else detail,
        enabled = allowed,
    )
}
