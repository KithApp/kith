package dev.alessiodam.kith.manage

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.core.EventLevel
import dev.alessiodam.kith.core.LevelSlot
import dev.alessiodam.kith.core.ServerCommand
import dev.alessiodam.kith.settings.Form
import dev.alessiodam.kith.settings.Group
import dev.alessiodam.kith.settings.Input
import dev.alessiodam.kith.settings.SettingsPage
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note

@Composable
fun EventLevelsPage(state: AppState, model: ManageModel, back: () -> Unit) {
    SettingsPage(
        "Advanced permissions",
        "The level a person needs to send each kind of event. The switches of the roles cover the usual ones, so change these only when you know what they do.",
        back,
    ) {
        val levels = model.levels
        if (levels == null) {
            Note("Loading the levels.")
            return@SettingsPage
        }
        val edit = { title: String, slot: LevelSlot, level: Long ->
            state.overlay = Overlay.Asked(
                Form(
                    title,
                    "A whole number. Members have 0, moderators 50, admins 100.",
                    "Save",
                    listOf(Input("Level", given = "$level")),
                ) { values, _ -> setEventLevel(state, model, slot, values[0]) },
            )
        }
        Group("Everything else") {
            LevelRow("Messages of any other type", levels.messages, levels.canEdit) {
                edit("Messages of any other type", LevelSlot.Messages, levels.messages)
            }
            LevelRow("Settings of any other type", levels.state, levels.canEdit) {
                edit("Settings of any other type", LevelSlot.State, levels.state)
            }
            LevelRow("New members start with", levels.members, levels.canEdit) {
                edit("New members start with", LevelSlot.Members, levels.members)
            }
        }
        Group("Single event types") {
            levels.events.forEach { entry: EventLevel ->
                val slot = LevelSlot.Event(entry.event)
                val title = eventTitle(entry.event)
                LevelRow(
                    title ?: entry.event,
                    entry.level,
                    levels.canEdit,
                    detail = entry.event.takeIf { title != null },
                    onReset = {
                        model.send(ServerCommand.SetEventLevel(model.id, slot, null))
                    },
                ) { edit(title ?: entry.event, slot, entry.level) }
            }
            if (levels.canEdit) {
                Button("Add an event type", {
                    state.overlay = Overlay.Asked(
                        Form(
                            "Add an event type",
                            "People below the level can't send it.",
                            "Add",
                            listOf(Input("Event type, like m.room.topic"), Input("Level")),
                        ) { values, _ ->
                            setEventLevel(state, model, LevelSlot.Event(values[0]), values[1])
                        },
                    )
                })
            }
        }
    }
}

private fun setEventLevel(state: AppState, model: ManageModel, slot: LevelSlot, typed: String) {
    val level = typed.toLongOrNull()
    if (level == null) {
        state.toasts.error("The level must be a whole number.")
    } else {
        model.send(ServerCommand.SetEventLevel(model.id, slot, level))
    }
}

@Composable
private fun LevelRow(
    title: String,
    level: Long,
    editable: Boolean,
    detail: String? = null,
    onReset: (() -> Unit)? = null,
    onEdit: () -> Unit,
) {
    ListRow(title, detail = detail) {
        if (onReset != null && editable) {
            Button("Default", onReset, kind = ButtonKind.Quiet)
        }
        Button("$level", onEdit, enabled = editable)
    }
}
