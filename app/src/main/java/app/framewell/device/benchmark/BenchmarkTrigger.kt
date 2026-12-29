package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import app.framewell.device.PressureLevel
import app.framewell.device.deviceCall
import app.framewell.device.pressure.BatteryReading
import kotlinx.serialization.Serializable

internal object BenchmarkTrigger {
    fun shouldRun(
        profile: DeviceProfile?,
        identity: BuildIdentity,
        exporting: Boolean,
        pressureLevel: PressureLevel,
        battery: BatteryReading,
    ): Boolean = deviceCall<TriggerRequest, Boolean>(
        "benchmarkTrigger",
        TriggerRequest(profile, identity, exporting, pressureLevel, battery),
    )
}

@Serializable
internal class TriggerRequest(
    val profile: DeviceProfile?,
    val identity: BuildIdentity,
    val exporting: Boolean,
    val pressure: PressureLevel,
    val battery: BatteryReading,
)
