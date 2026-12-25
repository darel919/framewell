package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import app.framewell.device.PressureLevel
import app.framewell.device.pressure.BatteryReading

internal object BenchmarkTrigger {
    private const val MIN_BATTERY_PCT = 15f

    fun shouldRun(
        profile: DeviceProfile?,
        identity: BuildIdentity,
        exporting: Boolean,
        pressureLevel: PressureLevel,
        battery: BatteryReading,
    ): Boolean {
        val hasMatchingProfile = profile != null && identity.matches(profile)
        return !hasMatchingProfile &&
            !exporting &&
            pressureLevel == PressureLevel.Nominal &&
            (battery.charging || battery.capacityPct >= MIN_BATTERY_PCT)
    }
}
