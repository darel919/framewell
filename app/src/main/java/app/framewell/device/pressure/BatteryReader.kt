package app.framewell.device.pressure

import android.content.Context
import android.os.BatteryManager
import kotlin.math.abs
import kotlinx.serialization.Serializable

internal class BatteryReader(context: Context) {
    private val battery = context.getSystemService(BatteryManager::class.java)

    fun read(): BatteryReading {
        val capacity = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
        val charging = battery.isCharging
        return BatteryReading(
            capacityPct = if (capacity == UNKNOWN) FULL_PCT else capacity.toFloat(),
            charging = charging,
            drainPctPerHour = if (charging) 0f else drainPctPerHour(capacity),
        )
    }

    private fun drainPctPerHour(capacity: Int): Float {
        val currentUa = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW)
        val counterUah = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER)
        if (currentUa == UNKNOWN || counterUah == UNKNOWN || capacity <= 0) return 0f
        val fullUah = counterUah * 100f / capacity
        if (fullUah <= 0f) return 0f
        return abs(currentUa).toFloat() / fullUah * 100f
    }

    private companion object {
        const val UNKNOWN = Int.MIN_VALUE
        const val FULL_PCT = 100f
    }
}

@Serializable
internal data class BatteryReading(val capacityPct: Float, val charging: Boolean, val drainPctPerHour: Float)
