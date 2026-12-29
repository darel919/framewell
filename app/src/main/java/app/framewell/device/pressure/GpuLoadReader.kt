package app.framewell.device.pressure

import app.framewell.device.Reading
import java.io.File
import java.io.IOException

internal class GpuLoadReader(private val busyFile: File = File(KGSL_BUSY_PATH)) {
    fun read(): Reading<Float> = try {
        parseBusyPercent(busyFile.readText())
    } catch (error: IOException) {
        unreadable()
    } catch (error: SecurityException) {
        unreadable()
    }

    private fun unreadable(): Reading<Float> = Reading.Unavailable("GPU busy counter cannot be read")

    private companion object {
        const val KGSL_BUSY_PATH = "/sys/class/kgsl/kgsl-3d0/gpubusy"
    }
}

internal fun parseBusyPercent(text: String): Reading<Float> {
    val fields = text.trim().split(WHITESPACE)
    val busy = fields.getOrNull(0)?.toLongOrNull()
    val total = fields.getOrNull(1)?.toLongOrNull()
    if (fields.size != 2 || busy == null || total == null) {
        return Reading.Unavailable("GPU busy counter has an unexpected format")
    }
    if (total <= 0L) return Reading.Unavailable("GPU busy counter reports no elapsed time")
    return Reading.Available((busy.toFloat() / total * PERCENT).coerceIn(0f, PERCENT))
}

private val WHITESPACE = Regex("\\s+")
private const val PERCENT = 100f
