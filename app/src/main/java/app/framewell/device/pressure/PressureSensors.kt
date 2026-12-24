package app.framewell.device.pressure

import android.content.Context

internal class PressureSensors(context: Context) {
    private val thermal = ThermalReader(context)
    private val memory = MemoryReader(context)
    private val battery = BatteryReader(context)
    private val cpu = CpuLoadMeter()

    fun read(): PressureInput {
        val memoryReading = memory.read()
        val batteryReading = battery.read()
        return PressureInput(
            thermalStatus = thermal.status(),
            thermalHeadroom = thermal.headroom(),
            cpuLoad = cpu.sample(),
            memAvailableFraction = memoryReading.availableFraction,
            lowMemory = memoryReading.lowMemory,
            batteryDrainPctPerHour = batteryReading.drainPctPerHour,
            batteryPct = batteryReading.capacityPct,
            charging = batteryReading.charging,
        )
    }
}
