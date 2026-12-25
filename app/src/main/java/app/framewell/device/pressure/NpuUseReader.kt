package app.framewell.device.pressure

import app.framewell.device.Reading

internal object NpuUseReader {
    fun read(): Reading<Float> = Reading.Unavailable("NPU use counters are not readable by apps")
}
