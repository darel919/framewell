package app.framewell.export

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ClockGateTest {
    @Test
    fun otherInputsWaitUntilTheClockHasRegistered() {
        val gate = ClockGate()
        gate.close()

        assertNull(gate.pass(isClock = false) { "video" })
        assertNull(gate.pass<String>(isClock = true) { null })
        assertNull(gate.pass(isClock = false) { "video" })
        assertEquals("clock", gate.pass(isClock = true) { "clock" })
        assertEquals("video", gate.pass(isClock = false) { "video" })
    }
}
