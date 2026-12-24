package app.framewell.export

import app.framewell.model.Project
import app.framewell.render.OutputFormat
import app.framewell.render.RenderOptions
import kotlin.math.min

data class OutputSize(val width: Int, val height: Int)

internal fun ExportPreset.outputFor(sequence: Project): OutputSize? {
    if (!fitsSequence(sequence)) return null
    val format = OutputFormat.of(sequence, RenderOptions(useProxies = false, heightLimit = heightLimit(sequence)))
    return OutputSize(format.width, format.height)
}

internal fun ExportPreset.heightLimit(sequence: Project): Int {
    val shortSide = min(sequence.width, sequence.height).coerceAtLeast(1)
    return ((sequence.height.toLong() * shortEdge + shortSide / 2) / shortSide).toInt()
}

private fun ExportPreset.fitsSequence(sequence: Project): Boolean {
    if (!exact) return true
    val shortSide = min(sequence.width, sequence.height)
    if (shortSide < shortEdge) return false
    return delivery?.matchesAspect(sequence.width, sequence.height) ?: true
}
