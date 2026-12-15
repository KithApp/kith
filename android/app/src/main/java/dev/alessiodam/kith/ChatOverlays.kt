package dev.alessiodam.kith

import androidx.compose.runtime.Composable
import dev.alessiodam.kith.chat.MenuRights
import dev.alessiodam.kith.chat.MessageAction
import dev.alessiodam.kith.chat.MessageMenu
import dev.alessiodam.kith.chat.plainOf
import dev.alessiodam.kith.chat.readersOf
import dev.alessiodam.kith.core.MembershipChange
import dev.alessiodam.kith.core.Mention
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.core.Moderation
import dev.alessiodam.kith.core.ReportTarget
import dev.alessiodam.kith.core.RoomCommand
import dev.alessiodam.kith.core.SecurityCommand
import dev.alessiodam.kith.members.ProfileRow
import dev.alessiodam.kith.members.ProfileSheet
import dev.alessiodam.kith.packs.customEmoji
import dev.alessiodam.kith.picker.PickerTarget
import dev.alessiodam.kith.picker.gifIn
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.Ask
import dev.alessiodam.kith.state.ChatModel
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.Page
import dev.alessiodam.kith.state.Side
import dev.alessiodam.kith.state.openSearch
import dev.alessiodam.kith.state.quote
import dev.alessiodam.kith.state.react
import dev.alessiodam.kith.state.showSource
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.ui.MenuRow
import dev.alessiodam.kith.ui.Sheet

@Composable
fun MenuOf(state: AppState, chat: ChatModel, menu: Overlay.Menu, onClosed: () -> Unit) {
    val row = menu.row
    val id = row.message.id
    val gif = gifIn(row.message, row.link?.let(state.previews::get)?.gif)
    MessageMenu(
        row,
        MenuRights(
            chat.members.listing?.canRedact == true,
            chat.canPin,
            id.value in chat.pins,
            menu.conversation.rootId != null,
            gif?.let { state.gifs.isFavorite(it.url) },
        ),
        state.emoji.settings.quickReactions,
        { state.react(id, it) },
        { state.overlay = Overlay.Picker(PickerTarget({ state.react(id, it) })) },
        { action ->
            when (action) {
                MessageAction.Reply -> menu.conversation.composer.reply(id)
                MessageAction.Edit -> edit(state, menu)
                MessageAction.OpenThread, MessageAction.CreateThread -> chat.openThread(id.value)
                MessageAction.CopyText -> state.copy(plainOf(row.message))
                MessageAction.SelectText ->
                    state.overlay = Overlay.SelectText(plainOf(row.message))
                MessageAction.Pin -> state.client.pin(id, true)
                MessageAction.Unpin -> state.client.pin(id, false)
                MessageAction.CopyLink ->
                    state.client.room(RoomCommand.MakeLink(chat.room.id, id.value))
                MessageAction.Delete -> state.overlay = Overlay.Reason(Ask.Delete(id))
                MessageAction.Report -> state.overlay = Overlay.Reason(
                    Ask.Report(ReportTarget.Message(chat.room.id, id.value), "this message"),
                )
                MessageAction.Forward -> state.overlay = Overlay.Forward(id)
                MessageAction.Source -> state.showSource(id)
                MessageAction.Quote -> state.quote(row, menu.conversation)
                MessageAction.Favorite, MessageAction.Unfavorite ->
                    gif?.let(state.gifs::toggleFavorite)
                MessageAction.CopyEmoji ->
                    state.overlay = Overlay.CopyEmoji(customEmoji(row.message))
                MessageAction.Readers -> state.overlay =
                    Overlay.Readers(readersOf(menu.conversation.rows, id.value))
            }
        },
        onClosed,
    )
}

private fun edit(state: AppState, menu: Overlay.Menu) {
    val message = menu.row.message
    val composer = menu.conversation.composer
    val poll = (message.body as? MessageBody.Poll)?.value
    if (poll == null) {
        composer.edit(message.id, plainOf(message))
    } else {
        state.overlay = Overlay.NewPoll(composer, edited = message.id to poll)
    }
}

@Composable
fun ProfileOf(state: AppState, shown: Overlay.Profile, onClosed: () -> Unit) {
    val people = state.people
    ProfileSheet(
        shown.userId,
        shown.name,
        people.nicknames[shown.userId],
        shown.avatar,
        people.card?.takeIf { it.userId == shown.userId },
        people.presence[shown.userId],
        state.rooms.view.space != null,
        state.clock::time,
        profileRows(state, shown),
        onClosed,
    )
}

private fun profileRows(state: AppState, shown: Overlay.Profile): List<ProfileRow> = buildList {
    val userId = shown.userId
    val name = state.people.name(userId, shown.name)
    val own = userId == state.people.userId
    val chat = state.chat
    if (!own) {
        add(ProfileRow(Icons.Message, "Message") {
            state.client.changeMembership(MembershipChange.StartDirect(userId))
        })
    }
    chat?.let { open ->
        add(ProfileRow(Icons.Mention, "Mention") {
            val thread = (open.side as? Side.Thread)?.conversation
            if (thread == null) {
                open.show(null)
            }
            (thread ?: open.main).composer.mention(Mention.User(userId, shown.name))
        })
    }
    add(ProfileRow(Icons.Copy, "Copy user ID") { state.copy(userId) })
    if (own) {
        return@buildList
    }
    val nicknamed = userId in state.people.nicknames
    add(ProfileRow(Icons.AccountEdit, if (nicknamed) "Change nickname" else "Set nickname", steps = true) {
        state.overlay = Overlay.Nickname(userId, shown.name)
    })
    val ignored = userId in state.people.ignored
    add(
        ProfileRow(
            if (ignored) Icons.Eye else Icons.EyeOff,
            if (ignored) "Stop ignoring" else "Ignore",
        ) { state.client.setIgnored(userId, !ignored) },
    )
    add(ProfileRow(Icons.ShieldLock, "Verify") {
        state.client.security(SecurityCommand.VerifyUser(userId))
    })
    val member = chat?.members?.find(userId)
    val moderate = { moderation: Moderation ->
        chat?.let {
            val ask = Ask.Moderate(it.room.id, userId, name, moderation)
            state.overlay = Overlay.Reason(ask)
        }
        Unit
    }
    if (member?.canKick == true) {
        add(ProfileRow(Icons.AccountRemove, "Remove from the room", true, steps = true) {
            moderate(Moderation.KICK)
        })
    }
    if (member?.canBan == true) {
        add(ProfileRow(Icons.Ban, "Ban", true, steps = true) { moderate(Moderation.BAN) })
    }
    add(ProfileRow(Icons.Flag, "Report", true, steps = true) {
        state.overlay = Overlay.Reason(Ask.Report(ReportTarget.User(userId), name))
    })
}

@Composable
fun ChatMenu(state: AppState, chat: ChatModel, onClosed: () -> Unit) {
    Sheet(onClosed, title = chat.room.name) { sheet ->
        MenuRow(Icons.Search, "Search", { sheet.close { state.openSearch(chat) } })
        MenuRow(Icons.Thread, "Threads", { sheet.close { chat.show(Side.Threads) } })
        MenuRow(Icons.Pin, "Pinned messages", { sheet.close { chat.show(Side.Pins) } })
        val room = chat.room
        MenuRow(Icons.BellOutline, "Notifications", {
            sheet.step { state.overlay = Overlay.Notify(room.id, room.name, false) }
        }, opens = true)
        if (!room.isDirect) {
            MenuRow(Icons.AccountPlus, "Invite people", {
                sheet.close { state.page = Page.Invite(room.id) }
            })
        }
        MenuRow(Icons.Settings, "Room settings", {
            sheet.close { state.page = Page.RoomSettings(room.id) }
        })
    }
}
