package dev.alessiodam.kith.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.alessiodam.kith.calls.joinCall
import dev.alessiodam.kith.calls.rememberMicrophone
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.RoomRights
import dev.alessiodam.kith.members.MembersPane
import dev.alessiodam.kith.members.memberRows
import dev.alessiodam.kith.search.SearchPane
import dev.alessiodam.kith.rooms.presenceColor
import dev.alessiodam.kith.state.AppState
import dev.alessiodam.kith.state.ChatModel
import dev.alessiodam.kith.state.Overlay
import dev.alessiodam.kith.state.Page
import dev.alessiodam.kith.state.Side
import dev.alessiodam.kith.state.allows
import dev.alessiodam.kith.state.closeRoom
import dev.alessiodam.kith.state.shownName
import dev.alessiodam.kith.theme.Icons
import dev.alessiodam.kith.theme.LocalType
import dev.alessiodam.kith.theme.Palette
import dev.alessiodam.kith.theme.Sizes
import dev.alessiodam.kith.ui.Avatar
import dev.alessiodam.kith.ui.Header
import dev.alessiodam.kith.ui.IconButton
import dev.alessiodam.kith.ui.Line
import dev.alessiodam.kith.ui.SidePane
import kotlinx.coroutines.delay

private const val SEARCH_DELAY_MS = 150L

@Composable
fun ChatScreen(state: AppState, chat: ChatModel) {
    var lastSide by remember(chat) { mutableStateOf(chat.side) }
    chat.side?.let { lastSide = it }
    SidePane(
        chat.side != null,
        chat::closeSide,
        below = { ChatPane(state, chat) },
    ) {
        when (val side = lastSide) {
            Side.Members -> MembersOf(state, chat)
            Side.Pins -> PinsPane(state, chat)
            is Side.Search -> SearchPane(state, chat, side.model)
            Side.Threads -> ThreadsPane(state, chat)
            is Side.Thread -> Column(
                Modifier
                    .fillMaxSize()
                    .background(Palette.Background),
            ) {
                Header("Thread", detail = roomTitle(chat), back = chat::closeSide)
                ConversationView(
                    state,
                    chat,
                    side.conversation,
                    "Reply in thread",
                    Modifier.weight(1f),
                )
            }
            null -> Unit
        }
    }
}

@Composable
private fun roomTitle(chat: ChatModel) =
    chat.room.directUser?.let { shownName(it, chat.room.name) } ?: chat.room.name

@Composable
private fun ChatPane(state: AppState, chat: ChatModel) {
    Column(
        Modifier
            .fillMaxSize()
            .background(Palette.Background),
    ) {
        val room = chat.room
        val presence = room.directUser?.let { presenceColor(state.people.presence[it]?.presence) }
        val picture = @Composable {
            Avatar(room.directUser ?: room.id, room.avatar, Sizes.AvatarList, presence = presence)
        }
        Header(
            roomTitle(chat),
            detail = room.topic,
            back = state::closeRoom,
            picture = picture.takeIf { room.isDirect || room.avatar != null },
        ) {
            VoiceButton(state, chat)
            IconButton(Icons.Members, "Members", { chat.show(Side.Members) })
            IconButton(Icons.More, "Room menu", { state.overlay = Overlay.ChatMenu(chat) })
        }
        ConversationView(
            state,
            chat,
            chat.main,
            "Message ${roomTitle(chat)}",
            Modifier.weight(1f),
        )
    }
}

@Composable
private fun VoiceButton(state: AppState, chat: ChatModel) {
    val withMicrophone = rememberMicrophone(state)
    val id = chat.room.id
    val people = (state.rooms.room(id) ?: chat.room).callMembers.size
    val here = state.call.state?.roomId == id
    if (!here && !chat.room.rights.allows(RoomRights::call)) {
        return
    }
    if (people > 0) {
        Line("$people", style = LocalType.current.small, color = Palette.Live)
    }
    IconButton(
        Icons.Phone,
        when {
            here -> "Call view"
            people == 0 -> "Join voice"
            people == 1 -> "Join voice, 1 person is in the call"
            else -> "Join voice, $people people are in the call"
        },
        {
            if (here) state.call.show(true) else withMicrophone { state.joinCall(id) }
        },
        color = if (people > 0 || here) Palette.Live else Palette.TextSecondary,
    )
}

@Composable
private fun MembersOf(state: AppState, chat: ChatModel) {
    val search = rememberTextFieldState()
    val people = state.people
    val model = chat.members
    val query = search.text.toString()
    LaunchedEffect(model) { model.open(state.rooms.view.space) }
    LaunchedEffect(query) {
        delay(SEARCH_DELAY_MS)
        model.search(query, people.nicknames)
    }
    val listed = model.listing?.members.orEmpty()
    val rows = remember(listed, people.presence, people.nicknames, query, model.roles) {
        memberRows(listed, people.presence, people.nicknames, query, model::roleName)
    }
    val shown = remember(listed, model.pages.toMap()) {
        (listed + model.pages.values.flatten()).mapTo(HashSet()) { it.userId }
    }
    LaunchedEffect(shown) { people.watch("members", shown) }
    DisposableEffect(model) { onDispose { people.watch("members", emptySet()) } }
    MembersPane(
        model,
        people,
        rows,
        search,
        chat::closeSide,
        { state.page = Page.Invite(chat.room.id) }
            .takeIf { chat.room.rights.allows(RoomRights::invite) },
    ) { state.openProfile(it.userId, it.name, it.avatar) }
}
