package app.framewell.device.pressure

import android.content.Context
import android.os.PowerManager

internal class ThermalReader(context: Context) {
    private val power = context.getSystemService(PowerManager::class.java)

    fun status(): Int = power.currentThermalStatus

    fun headroom(): Float? = power.getThermalHeadroom(FORECAST_SECONDS).takeIf { it.isFinite() }

    private companion object {
        const val FORECAST_SECONDS = 10
    }
}
