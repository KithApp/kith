package dev.alessiodam.kith.settings

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.chat.trimmed
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.core.PolicyCommand
import dev.alessiodam.kith.core.PolicyKind
import dev.alessiodam.kith.core.PolicyList
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Button
import dev.alessiodam.kith.ui.ButtonKind
import dev.alessiodam.kith.ui.Choices
import dev.alessiodam.kith.ui.Field
import dev.alessiodam.kith.ui.Keyboards
import dev.alessiodam.kith.ui.ListRow
import dev.alessiodam.kith.ui.Note
import dev.alessiodam.kith.ui.SlidingPane

private const val SHOWN_RULES = 100

@Composable
fun BlockListsPage(state: AppState, back: () -> Unit) {
    var open by remember { mutableStateOf<String?>(null) }
    var last by remember { mutableStateOf<String?>(null) }
    open?.let { last = it }
    val close = { open = null }
    SlidingPane(open != null, close, below = { BlockLists(state, back) { open = it } }) {
        state.settings.policies?.lists?.firstOrNull { it.roomId == last }
            ?.let { BlockListPage(state, it, close) }
    }
}

@Composable
private fun BlockLists(state: AppState, back: () -> Unit, onOpen: (String) -> Unit) {
    val policies = state.settings.policies
    val address = rememberTextFieldState()
    val name = rememberTextFieldState()
    SettingsPage(
        "Block lists",
        "Shared lists of people, rooms and homeservers. Messages and invites of blocked people are hidden.",
        back,
    ) {
        Group("Your lists") {
            val lists = policies?.lists.orEmpty()
            if (lists.isEmpty()) {
                Note("You use no block list. Follow one, or make your own.")
            }
            lists.forEach { shown ->
                val count = policies?.rules.orEmpty().count { it.listId == shown.roomId }
                ActionRow(
                    shown.name,
                    when (count) {
                        0 -> "No rules"
                        1 -> "1 rule"
                        else -> "$count rules"
                    },
                    if (shown.canEdit) "Edit" else "Show",
                    { onOpen(shown.roomId) },
                )
                Button(
                    "Stop using",
                    { state.client.policy(PolicyCommand.Unsubscribe(shown.roomId)) },
                    kind = ButtonKind.Quiet,
                )
            }
        }
        Group("Follow a list") {
            Note("Joins the room of the list, so its rules stay up to date.")
            val follow = {
                val wanted = address.trimmed()
                if (wanted.startsWith('#') || wanted.startsWith('!') || "matrix.to/" in wanted) {
                    state.followList(wanted)
                    address.clearText()
                } else {
                    state.toasts.error("Enter the address of a list, like #list:example.org.")
                }
            }
            Field(address, "#list:example.org", keyboard = Keyboards.Url, onDone = follow) {
                Button("Follow", follow)
            }
        }
        Group("Make your own") {
            Note("Only you can change it, until you invite others to its room.")
            val create = {
                if (name.trimmed().isNotEmpty()) {
                    state.client.policy(PolicyCommand.Create(name.trimmed()))
                    name.clearText()
                }
            }
            Field(name, "Name of the list", onDone = create) { Button("Create", create) }
        }
    }
}

@Composable
private fun BlockListPage(state: AppState, list: PolicyList, back: () -> Unit) {
    val filter = rememberTextFieldState()
    val entity = rememberTextFieldState()
    val reason = rememberTextFieldState()
    var kind by remember { mutableIntStateOf(0) }
    val kinds = listOf(
        PolicyKind.USER to "@name:example.org",
        PolicyKind.ROOM to "!room:example.org",
        PolicyKind.HOMESERVER to "example.org",
    )
    val rules = state.settings.policies?.rules.orEmpty()
        .filter { it.listId == list.roomId && it.entity.contains(filter.trimmed(), true) }
    SettingsPage(list.name, null, back) {
        if (list.canEdit) {
            Group("Add a rule") {
                Choices(kinds.map { label(it.first) }, kind) { kind = it }
                Note("Use * for any text, like *.example.org.")
                Field(entity, kinds[kind].second, keyboard = Keyboards.Url)
                Field(reason, "Reason", Modifier.padding(vertical = Sizes.Gap))
                Button("Add", {
                    if (entity.trimmed().isNotEmpty()) {
                        state.client.policy(
                            PolicyCommand.AddRule(
                                list.roomId,
                                kinds[kind].first,
                                entity.trimmed(),
                                reason.trimmed(),
                            ),
                        )
                        entity.clearText()
                        reason.clearText()
                    }
                }, kind = ButtonKind.Primary)
            }
        }
        Group("Rules") {
            Field(filter, "Filter the rules", keyboard = Keyboards.Search)
            if (rules.isEmpty()) {
                Note(
                    if (filter.trimmed().isEmpty()) {
                        "This list has no rules yet."
                    } else {
                        "No rule matches."
                    },
                )
            }
            rules.take(SHOWN_RULES).forEach { rule ->
                val detail = listOfNotNull(label(rule.kind), rule.reason).joinToString()
                if (list.canEdit) {
                    ActionRow(rule.entity, detail, "Remove", {
                        state.client.policy(PolicyCommand.RemoveRule(rule))
                    })
                } else {
                    ListRow(rule.entity, detail = detail)
                }
            }
            if (rules.size > SHOWN_RULES) {
                Note("Showing $SHOWN_RULES of ${rules.size}. Type to find the others.")
            }
        }
    }
}

private fun label(kind: PolicyKind) = when (kind) {
    PolicyKind.USER -> "Person"
    PolicyKind.ROOM -> "Room"
    PolicyKind.HOMESERVER -> "Homeserver"
}

fun AppState.followList(address: String) {
    val known = rooms.find(address)
    if (known == null) {
        followed = address
        client.changeMembership(MembershipChange.JoinAddress(address))
    } else {
        client.policy(PolicyCommand.Subscribe(known))
    }
}
