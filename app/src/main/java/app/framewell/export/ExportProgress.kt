package app.framewell.export

import android.os.SystemClock
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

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
        val estimate = estimate()
        return ExportState.Running(
            progress = estimate.progress,
            etaSeconds = estimate.etaSeconds,
            note = note,
            playheadUs = playheadUs,
            durationUs = durationUs,
        )
    }

    private fun estimate(): ProgressEstimate = CoreJson.format.decodeFromJsonElement(
        ProgressEstimate.serializer(),
        askCore("export", "progressEstimate") {
            put("units", units)
            put("completed", completed)
            put("unitFraction", unitFraction)
            put("activeMillis", activeMillis())
        },
    )

    private fun activeMillis(): Long {
        val running = resumedAt?.let { started -> SystemClock.elapsedRealtime() - started } ?: 0L
        return accumulatedMillis + running
    }
}

@Serializable
private data class ProgressEstimate(val progress: Float, val etaSeconds: Long? = null)
