package app.framewell.export

import android.os.SystemClock

internal class ExportProgress(private val units: Int, private val durationUs: Long) {
    private var completed = 0
    private var unitFraction = 0f
    private var playheadUs = 0L
    private var accumulatedMillis = 0L
    private var resumedAt: Long? = SystemClock.elapsedRealtime()

    fun advance(fraction: Float, playheadUs: Long) {
        unitFraction = fraction
        this.playheadUs = playheadUs
    }

    fun completeUnit() {
        completed++
        unitFraction = 0f
    }

    fun pauseClock() {
        val started = resumedAt ?: return
        accumulatedMillis += SystemClock.elapsedRealtime() - started
        resumedAt = null
    }

    fun resumeClock() {
        if (resumedAt == null) resumedAt = SystemClock.elapsedRealtime()
    }

    fun snapshot(note: String): ExportState.Running {
        val fraction = ((completed + unitFraction) / units).coerceIn(0f, 1f)
        return ExportState.Running(
            progress = fraction,
            etaSeconds = etaSeconds(fraction),
            note = note,
            playheadUs = playheadUs,
            durationUs = durationUs,
        )
    }

    private fun etaSeconds(fraction: Float): Long? {
        if (fraction < MIN_FRACTION_FOR_ETA) return null
        val remainingMillis = activeMillis() * (1f - fraction) / fraction
        return (remainingMillis / 1000f).toLong()
    }

    private fun activeMillis(): Long {
        val running = resumedAt?.let { started -> SystemClock.elapsedRealtime() - started } ?: 0L
        return accumulatedMillis + running
    }

    private companion object {
        const val MIN_FRACTION_FOR_ETA = 0.02f
    }
}
