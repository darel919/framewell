package app.framewell.device.pressure

import app.framewell.device.PressureSample

internal class PressureHistory(private val capacity: Int) {
    private val samples = ArrayDeque<PressureSample>(capacity)

    @Synchronized
    fun add(sample: PressureSample) {
        if (samples.size == capacity) samples.removeFirst()
        samples.addLast(sample)
    }

    @Synchronized
    fun snapshot(): List<PressureSample> = samples.toList()
}
