package dev.alessiodam.kith.transfers

import dev.alessiodam.kith.chat.ChatRow
import dev.alessiodam.kith.chat.Start
import dev.alessiodam.kith.core.Transfer
import dev.alessiodam.kith.core.TransferStage
import dev.alessiodam.kith.sampleMessage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class TransfersTest {
    private fun transfer(stage: TransferStage, incoming: Boolean = false, id: String = "a") =
        Transfer(id, "@bob:localhost", "tape.wav", 2000uL, incoming, 7uL, stage)

    private fun after(vararg stages: TransferStage, incoming: Boolean = false) =
        stages.fold(emptyList<Entry>()) { entries, stage -> follow(entries, transfer(stage, incoming)) }

    private fun row(id: String, minutes: Int, start: Start) =
        ChatRow.Text(sampleMessage(id, "Bob", minutes), id, "", null, null, start)

    private val rows = listOf(row("a", 0, Start.Group), row("b", 2, Start.Same), row("c", 4, Start.Same))

    private fun spot(minutes: Int) = Spot("$minutes", sampleMessage("x", "Bob", minutes).timestampMs)

    @Test
    fun aTransferHangsBelowTheLastMessageBeforeIt() {
        val placed = placeTransfers(rows, listOf(spot(9), spot(3), spot(2)), true, true)
        assertEquals(setOf("b", "c"), placed.below.keys)
        assertEquals(listOf("2", "3"), placed.below.getValue("b").map { it.id })
        assertEquals(listOf(Start.Group, Start.Same, Start.Group), placed.rows.map { (it as ChatRow.Text).start })
    }

    @Test
    fun aTransferOutsideTheLoadedHistoryWaits() {
        val early = listOf(spot(-5))
        assertTrue(placeTransfers(rows, early, false, true).above.isEmpty())
        assertEquals(early, placeTransfers(rows, early, true, true).above)
        val day = ChatRow.Day("day", "Today")
        assertEquals(setOf("day"), placeTransfers(listOf(day) + rows, early, true, true).below.keys)
        assertEquals(early, placeTransfers(emptyList(), early, true, true).above)
        assertTrue(placeTransfers(rows, listOf(spot(9)), true, false).below.isEmpty())
    }

    @Test
    fun aCancelledTransferOnlyStaysWhenItHadStarted() {
        val cancelled = TransferStage.Cancelled
        assertTrue(after(TransferStage.Offered, cancelled).isEmpty())
        val started = after(TransferStage.Offered, TransferStage.Connecting, cancelled)
        assertEquals(cancelled, started.single().transfer.stage)
    }

    @Test
    fun onlyTheSenderSeesThatAnOfferExpired() {
        val stages = arrayOf(TransferStage.Offered, TransferStage.Expired)
        assertTrue(after(*stages, incoming = true).isEmpty())
        assertEquals(1, after(*stages).size)
    }

    @Test
    fun aReceivedFileOffersWhatStillWorks() {
        val entry = Entry(transfer(TransferStage.Finished("/cache/file"), incoming = true))
        assertTrue(entry.working)
        val gone = entry.copy(saving = Saving.Gone)
        assertFalse(gone.working)
        assertTrue(statusOf(gone, false, "Bob").actions.isEmpty())
        val failed = entry.copy(saving = Saving.Failed)
        assertEquals(listOf(TransferAction.Retry), statusOf(failed, false, "Bob").actions)
    }

    @Test
    fun aRunningTransferShowsHowFarItIs() {
        val running = Entry(transfer(TransferStage.Running(500uL)))
        assertEquals(0.25f, statusOf(running, false, "Bob").progress)
    }
}
