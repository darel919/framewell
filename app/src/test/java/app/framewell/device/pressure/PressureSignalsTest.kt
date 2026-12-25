package app.framewell.device.pressure

import app.framewell.device.Reading
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class PressureSignalsTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun busyCounterIsReportedAsPercentOfElapsedTime() {
        val busy = folder.newFile("gpubusy").apply { writeText("250 1000\n") }
        assertEquals(Reading.Available(25f), GpuLoadReader(busy).read())
    }

    @Test
    fun missingGpuCounterIsUnavailableInsteadOfThrowing() {
        val absent = File(folder.root, "absent")
        assertEquals(Reading.Unavailable("GPU busy counter cannot be read"), GpuLoadReader(absent).read())
    }

    @Test
    fun npuUseIsUnavailableRatherThanInvented() {
        assertTrue(NpuUseReader.read(selection = null, timing = null, nowMs = 0L) is Reading.Unavailable)
    }
}
