package dev.alessiodam.kith

import dev.alessiodam.kith.core.Channel
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.RoomPlace
import dev.alessiodam.kith.core.RoomSummary

fun sampleRoom(id: String, direct: Boolean = false, unread: Int = 0) = RoomSummary(
    id = id,
    name = id,
    isDirect = direct,
    isSpace = false,
    isVoice = false,
    encrypted = false,
    unreadMessages = unread.toUInt(),
    unreadMentions = 0u,
    unreadIsEstimate = false,
    invited = false,
    invitedBy = null,
    knocked = false,
    markedUnread = false,
    place = RoomPlace.NORMAL,
    replacedBy = null,
    replaces = null,
    serverNotices = false,
    avatar = null,
    callMembers = emptyList(),
    directUser = if (direct) "@$id:localhost" else null,
    topic = "",
    address = null,
    joinedMembers = 2uL,
    parentSpace = null,
)

fun sampleChannel(
    id: String,
    kind: ChannelKind = ChannelKind.ROOM,
    depth: Int = 0,
    voice: Boolean = false,
) = Channel(id, id, kind, voice, "space", depth.toUByte())
