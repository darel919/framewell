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

    @Test
    fun readingsCrossTheBoundaryAsTaggedValues() {
        val input = PressureInput(
            thermalStatus = 0,
            thermalHeadroom = null,
            cpuLoad = 0f,
            memAvailableFraction = 1f,
            lowMemory = false,
            batteryDrainPctPerHour = 0f,
            batteryPct = 100f,
            charging = true,
        )
        val wire = PressureCore.wireInput(
            PressureSnapshot(input, gpu = Reading.Available(25f), npu = Reading.Unavailable("no NPU route")),
        )
        assertEquals("""{"available":25.0}""", wire.getValue("gpu").toString())
        assertEquals("""{"unavailable":"no NPU route"}""", wire.getValue("npu").toString())
    }
}
