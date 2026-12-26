package app.framewell.device.pressure

import android.content.Context
import android.os.SystemClock

internal class PressureSensors(context: Context) {
    private val thermal = ThermalReader(context)
    private val memory = MemoryReader(context)
    private val battery = BatteryReader(context)
    private val cpu = CpuLoadMeter()
    private val gpu = GpuLoadReader()

    fun read(): PressureSnapshot {
        val memoryReading = memory.read()
        val batteryReading = battery.read()
        val input = PressureInput(
            thermalStatus = thermal.status(),
            thermalHeadroom = thermal.headroom(),
            cpuLoad = cpu.sample(),
            memAvailableFraction = memoryReading.availableFraction,
            lowMemory = memoryReading.lowMemory,
            batteryDrainPctPerHour = batteryReading.drainPctPerHour,
            batteryPct = batteryReading.capacityPct,
            charging = batteryReading.charging,
        )
        return PressureSnapshot(
            input = input,
            gpu = gpu.read(),
            npu = NpuUseReader.read(selection = null, timing = null, nowMs = SystemClock.elapsedRealtime()),
        )
    }
}
