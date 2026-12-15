package dev.alessiodam.kith

import dev.alessiodam.kith.device.CrashHandler
import dev.alessiodam.kith.device.crashOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class CrashHandlerTest {
    private fun at(type: String, line: Int) = StackTraceElement(type, "run", "Place.kt", line)

    @Test
    fun aCrashNamesTheInnermostCauseAndOurTopFrameWithoutMessages() {
        val inner = IllegalStateException("@kay:example.org").apply {
            stackTrace = arrayOf(at("java.util.List", 1), at("dev.alessiodam.kith.Rooms", 2))
        }
        val outer = RuntimeException("secret", inner).apply {
            stackTrace = arrayOf(at("dev.alessiodam.kith.Main", 3))
        }
        val crash = crashOf(outer)
        assertEquals("java.lang.IllegalStateException at Place.kt:2", crash.kind)
        assertEquals(
            listOf("java.util.List.run", "dev.alessiodam.kith.Rooms.run", "dev.alessiodam.kith.Main.run"),
            crash.frames,
        )
        assertFalse("kay" in "$crash" || "secret" in "$crash")
    }

    @Test
    fun longStacksAndCirclesOfCausesEnd() {
        val first = RuntimeException()
        val second = RuntimeException(first)
        first.initCause(second)
        first.stackTrace = Array(500) { at("a.B", it) }
        assertEquals(60, crashOf(second).frames.size)
        val empty = RuntimeException().apply { stackTrace = emptyArray() }
        assertEquals("java.lang.RuntimeException", crashOf(empty).kind)
    }

    @Test
    fun theHandlerFromBeforeAlwaysRuns() {
        var seen: Throwable? = null
        val problem = RuntimeException()
        CrashHandler { _, given -> seen = given }.uncaughtException(Thread.currentThread(), problem)
        assertSame(problem, seen)
        assertTrue(crashOf(problem).frames.isNotEmpty())
    }
}
