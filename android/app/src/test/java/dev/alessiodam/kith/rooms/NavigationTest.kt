package dev.alessiodam.kith.rooms

import dev.alessiodam.kith.core.CallMember
import dev.alessiodam.kith.core.ChannelKind
import dev.alessiodam.kith.core.ParentSpace
import dev.alessiodam.kith.core.SpaceSummary
import dev.alessiodam.kith.sampleChannel
import dev.alessiodam.kith.sampleRoom
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NavigationTest {
    private fun names(navigation: Navigation) = navigation.sidebar.map { row ->
        when (row) {
            SidebarRow.Inbox -> "Inbox"
            is SidebarRow.MyDevices -> "Devices"
            is SidebarRow.Invites -> row.count.toString()
            is SidebarRow.Header -> row.title
            is SidebarRow.Category -> row.name
            is SidebarRow.Parent -> row.name
            is SidebarRow.Room -> row.room.id
            is SidebarRow.Caller -> row.userId
        }
    }

    @Test
    fun invitesBecomeOneEntryWithDirectMessagesFirst() {
        val rooms = listOf(
            sampleRoom("room-invite").copy(invited = true),
            sampleRoom("joined"),
            sampleRoom("dm-invite", direct = true).copy(invited = true),
        )
        val navigation = navigation(NavigationInput(rooms, emptyList()))
        assertEquals(listOf("Inbox", "Devices", "2", "Rooms", "joined"), names(navigation))
        assertEquals(listOf("dm-invite", "room-invite"), navigation.invites.map { it.room.id })
    }

    @Test
    fun homeShowsDirectMessagesAndRoomsOutsideSpaces() {
        val rooms = listOf(
            sampleRoom("dm", direct = true),
            sampleRoom("space").copy(isSpace = true),
            sampleRoom("channel", unread = 3),
            sampleRoom("loose"),
            sampleRoom("adopted").copy(parentSpace = ParentSpace("category", emptyList())),
        )
        val spaces = listOf(SpaceSummary("space", "S", null, listOf("channel", "category")))
        val navigation = navigation(NavigationInput(rooms, spaces))
        assertEquals(
            listOf("Inbox", "Devices", DIRECT_MESSAGES, "dm", "Rooms", "loose"),
            names(navigation),
        )
        assertEquals(listOf(false, true), navigation.rail.map { it.unread })
    }

    @Test
    fun mutedRoomsShowNoUnreadStateAndCanBeHidden() {
        val rooms = listOf(sampleRoom("quiet", unread = 5), sampleRoom("loud", unread = 2))
        val input = NavigationInput(rooms, emptyList(), muted = setOf("quiet"))
        val rows = navigation(input).sidebar.filterIsInstance<SidebarRow.Room>()
        assertEquals(listOf("", "2"), rows.map { it.room.note })
        val hidden = NavigationInput(
            rooms.take(1),
            emptyList(),
            muted = setOf("quiet"),
            hideMuted = true,
        )
        assertEquals(listOf("Inbox", "Devices"), names(navigation(hidden)))
    }

    @Test
    fun aSpaceSplitsLooseRoomsAndKeepsCategories() {
        val lounge = sampleRoom("lounge").copy(callMembers = listOf(CallMember("@bob", "Bob", null)))
        val channels = listOf(
            sampleChannel("lounge", voice = true),
            sampleChannel("general"),
            sampleChannel("Projects", ChannelKind.CATEGORY),
            sampleChannel("rust", depth = 1),
            sampleChannel("Deep", ChannelKind.CATEGORY, 1),
            sampleChannel("help", depth = 2),
        )
        val input = NavigationInput(listOf(lounge), emptyList(), channels, "space")
        val navigation = navigation(input)
        assertEquals(
            listOf("Text", "general", "Voice", "lounge", "@bob") +
                listOf("Projects", "rust", "Deep", "help"),
            names(navigation),
        )
        val levels = navigation.sidebar.filterIsInstance<SidebarRow.Room>()
        assertEquals(listOf(0, 0, 0, 1), levels.map { it.room.level })
    }

    @Test
    fun aSpaceWithoutJoinedRoomsShowsThemWithAHint() {
        val channels = listOf(sampleChannel("general"), sampleChannel("other"))
        val input = { joined: List<String> ->
            NavigationInput(
                joined.map { sampleRoom(it) },
                emptyList(),
                channels,
                "space",
                showUnjoined = false,
            )
        }
        assertTrue(navigation(input(emptyList())).joinHint)
        assertEquals(listOf("Text", "general"), names(navigation(input(listOf("general")))))
    }

    @Test
    fun roomsOfSpacesYouAreNotInGroupUnderTheSpaceName() {
        val outside = ParentSpace("outside", listOf("example.org"))
        val rooms = listOf(sampleRoom("first").copy(parentSpace = outside), sampleRoom("loose"))
        val unnamed = navigation(NavigationInput(rooms, emptyList()))
        assertEquals(listOf(outside), unnamed.unnamed)
        val names = mapOf<String, String?>("outside" to "Outside")
        val named = navigation(NavigationInput(rooms, emptyList(), spaceNames = names))
        assertEquals(listOf("Inbox", "Devices", "Rooms", "loose", "Outside", "first"), names(named))
    }
}
