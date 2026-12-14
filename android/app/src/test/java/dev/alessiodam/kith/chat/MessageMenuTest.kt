package dev.alessiodam.kith.chat

import androidx.compose.ui.text.font.FontFamily
import dev.alessiodam.kith.chat.text.TextPreparer
import dev.alessiodam.kith.core.Deletion
import dev.alessiodam.kith.core.Gif
import dev.alessiodam.kith.core.Image
import dev.alessiodam.kith.core.MediaRef
import dev.alessiodam.kith.core.Message
import dev.alessiodam.kith.core.MessageBody
import dev.alessiodam.kith.core.MessageId
import dev.alessiodam.kith.core.TimelineItem
import dev.alessiodam.kith.picker.gifIn
import dev.alessiodam.kith.sampleMessage
import java.time.ZoneOffset
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MessageMenuTest {
    private val builder = RowBuilder(
        Clock(ZoneOffset.UTC, true),
        TextPreparer(FontFamily.Monospace),
        { null },
        { _, _ -> },
    )

    private fun actions(message: Message, rights: MenuRights = MenuRights()) =
        messageActions(builder.build(TimelineItem.Message(message)) as ChatRow.Text, rights)

    @Test
    fun othersMessagesCanBeReportedButOnlyDeletedWithTheRight() {
        val message = sampleMessage("a", "Bob", 0)
        assertTrue(MessageAction.Report in actions(message))
        assertFalse(MessageAction.Delete in actions(message))
        assertFalse(MessageAction.Edit in actions(message))
        assertTrue(MessageAction.Delete in actions(message, MenuRights(canRedact = true)))
    }

    @Test
    fun onlySentPicturesAndLinkedGifsCanBeFavorites() {
        val media = MediaRef("mxc://localhost/cat", null)
        val image = Image(media, "cat.gif", 2u, 1u, true, null, null, false)
        val picture = sampleMessage("a", "Bob", 0, MessageBody.Image(image))
        val linked = Gif("https://gifs/cat", "https://gifs/cat.gif", 2u, 1u, null, false, null)
        assertEquals(media.key, gifIn(picture, null)?.url)
        assertEquals(linked.url, gifIn(sampleMessage("b", "Bob", 0), linked)?.url)
        assertNull(gifIn(sampleMessage("c", "Bob", 0), null))
        assertNull(gifIn(picture.copy(id = MessageId("a", false)), null))
        assertTrue(MessageAction.Favorite in actions(picture, MenuRights(favorite = false)))
        assertTrue(MessageAction.Unfavorite in actions(picture, MenuRights(favorite = true)))
    }

    @Test
    fun deletedMessagesKeepOnlyTheirLinkAndSource() {
        val message = sampleMessage("a", "Bob", 0, MessageBody.Redacted(Deletion(null, null)))
        val expected = listOf(MessageAction.CopyLink, MessageAction.Source)
        assertEquals(expected, actions(message, MenuRights(canRedact = true, canPin = true)))
    }
}
