package app.framewell.device.pressure

import android.content.Context
import android.os.SystemClock
import app.framewell.device.Reading

internal class PressureSensors(context: Context) {
    private val thermal = ThermalReader(context)
    private val memory = MemoryReader(context)
    private val battery = BatteryReader(context)
    private val cpu = CpuLoadMeter()
    private val gpu = GpuLoadReader()

    fun read(timelineFps: Float? = null): PressureSnapshot {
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
            gpuFrameShare = frameShare(timelineFps),
            npu = NpuUseReader.read(selection = null, timing = null, nowMs = SystemClock.elapsedRealtime()),
        )
    }

    private fun frameShare(timelineFps: Float?): Reading<Float> = when (val reading = timelineFps?.let(GpuFrameShare::read)) {
        is Reading.Available -> Reading.Available(reading.value.toFloat())
        is Reading.Unavailable -> reading
        null -> Reading.Unavailable("GPU frame timing is unavailable")
    }
}
