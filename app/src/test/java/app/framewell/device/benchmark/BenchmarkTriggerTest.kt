package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import app.framewell.device.PressureLevel
import app.framewell.device.pressure.BatteryReading
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BenchmarkTriggerTest {
    private val identity = BuildIdentity(versionCode = 7L, fingerprint = "os-1")
    private val charged = BatteryReading(capacityPct = 80f, charging = false, drainPctPerHour = 5f)

    @Test
    fun firstLaunchMeasuresWhenNothingIsStored() {
        assertTrue(allowed(profile = null))
    }

    @Test
    fun matchingStoredProfileIsReused() {
        assertFalse(allowed(profile = profileFor(7L, "os-1")))
    }

    @Test
    fun staleProfileFromAnotherBuildIsMeasuredAgain() {
        assertTrue(allowed(profile = profileFor(6L, "os-1")))
        assertTrue(allowed(profile = profileFor(7L, "os-0")))
    }

    @Test
    fun exportInProgressDefersTheBenchmark() {
        assertFalse(allowed(exporting = true))
    }

    @Test
    fun anyPressureDefersTheBenchmark() {
        assertFalse(allowed(pressureLevel = PressureLevel.Warn))
        assertFalse(allowed(pressureLevel = PressureLevel.Pause))
    }

    @Test
    fun lowUnpluggedBatteryDefersTheBenchmark() {
        assertFalse(allowed(battery = BatteryReading(capacityPct = 14f, charging = false, drainPctPerHour = 5f)))
        assertTrue(allowed(battery = BatteryReading(capacityPct = 14f, charging = true, drainPctPerHour = 0f)))
    }

    private fun allowed(
        profile: DeviceProfile? = null,
        exporting: Boolean = false,
        pressureLevel: PressureLevel = PressureLevel.Nominal,
        battery: BatteryReading = charged,
    ): Boolean = BenchmarkTrigger.shouldRun(profile, identity, exporting, pressureLevel, battery)
}
