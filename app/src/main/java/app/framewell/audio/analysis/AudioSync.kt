package app.framewell.audio.analysis

import kotlin.math.abs
import kotlin.math.sqrt

sealed interface SyncResult {
    data class Aligned(val shiftUs: Long, val confidence: Float) : SyncResult
    data class Refused(val reason: SyncRefusal) : SyncResult
}

enum class SyncRefusal { Silent, NoOverlap, NoMatch, Ambiguous }

private const val SILENT_PEAK = 0.001f
private const val MIN_OVERLAP_US = 2_000_000L
private const val PEAK_EXCLUSION_US = 250_000L
private const val MIN_CORRELATION = 0.4
private const val MIN_MARGIN = 0.15
private const val MIN_VARIANCE_PER_SQUARE_FRAME = 1e-12

fun estimateSync(
    reference: AudioEnvelope,
    target: AudioEnvelope,
    maxLagUs: Long,
    checkpoint: () -> Unit = {},
): SyncResult {
    require(reference.hopUs == target.hopUs) { "Envelopes must share one hop" }
    if (peakOf(reference) < SILENT_PEAK || peakOf(target) < SILENT_PEAK) return SyncResult.Refused(SyncRefusal.Silent)
    val hopUs = reference.hopUs
    val longest = maxOf(reference.values.size, target.values.size).toLong()
    val maxLag = minOf(maxLagUs / hopUs, longest).toInt()
    val minOverlap = minOf(reference.values.size, target.values.size, (MIN_OVERLAP_US / hopUs).toInt())
    val scores = DoubleArray(2 * maxLag + 1) { index ->
        checkpoint()
        correlationAt(reference.values, target.values, index - maxLag, minOverlap)
    }
    return bestAlignment(scores, maxLag, reference, target)
}

private fun bestAlignment(scores: DoubleArray, maxLag: Int, reference: AudioEnvelope, target: AudioEnvelope): SyncResult {
    val validLags = scores.indices.filter { !scores[it].isNaN() }
    val best = validLags.maxByOrNull { scores[it] } ?: return SyncResult.Refused(SyncRefusal.NoOverlap)
    val peak = scores[best]
    if (peak < MIN_CORRELATION) return SyncResult.Refused(SyncRefusal.NoMatch)
    val exclusion = (PEAK_EXCLUSION_US / reference.hopUs).toInt()
    val runnerUp = validLags
        .filter { abs(it - best) > exclusion }
        .maxOfOrNull { scores[it] } ?: 0.0
    val margin = peak - maxOf(runnerUp, 0.0)
    if (margin < MIN_MARGIN) return SyncResult.Refused(SyncRefusal.Ambiguous)
    val lag = (best - maxLag).toLong()
    val shiftUs = reference.startUs - target.startUs + lag * reference.hopUs
    return SyncResult.Aligned(shiftUs, margin.toFloat().coerceIn(0f, 1f))
}

private fun correlationAt(reference: FloatArray, target: FloatArray, lag: Int, minOverlap: Int): Double {
    val sums = OverlapSums()
    for (index in maxOf(0, -lag) until minOf(target.size, reference.size - lag)) {
        sums.add(target[index].toDouble(), reference[index + lag].toDouble())
    }
    return if (sums.count < minOverlap) Double.NaN else sums.correlation()
}

private fun peakOf(envelope: AudioEnvelope): Float = envelope.values.fold(0f) { peak, value -> maxOf(peak, value) }

private class OverlapSums {
    var count = 0
        private set
    private var sumX = 0.0
    private var sumY = 0.0
    private var sumXX = 0.0
    private var sumYY = 0.0
    private var sumXY = 0.0

    fun add(x: Double, y: Double) {
        count++
        sumX += x
        sumY += y
        sumXX += x * x
        sumYY += y * y
        sumXY += x * y
    }

    fun correlation(): Double {
        val n = count.toDouble()
        val varianceX = n * sumXX - sumX * sumX
        val varianceY = n * sumYY - sumY * sumY
        val floor = n * n * MIN_VARIANCE_PER_SQUARE_FRAME
        if (varianceX <= floor || varianceY <= floor) return 0.0
        return (n * sumXY - sumX * sumY) / sqrt(varianceX * varianceY)
    }
}
