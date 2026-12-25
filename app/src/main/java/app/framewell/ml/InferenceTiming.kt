package app.framewell.ml

internal class InferenceTiming(
    private val startedAtMs: Long,
    private val windowMs: Long = WINDOW_MS,
) {
    private val runs = mutableListOf<InferenceRun>()

    @Synchronized
    fun record(startMs: Long, endMs: Long) {
        if (endMs <= startMs) return
        runs += InferenceRun(startMs, endMs)
        runs.removeAll { run -> run.endMs <= endMs - windowMs }
    }

    @Synchronized
    fun busyPercent(nowMs: Long): Float? {
        val windowStartMs = maxOf(startedAtMs, nowMs - windowMs)
        val spanMs = nowMs - windowStartMs
        if (spanMs <= 0L) return null
        val busyMs = runs.sumOf { run -> run.overlapMs(windowStartMs, nowMs) }
        return (busyMs.toFloat() / spanMs * PERCENT).coerceIn(0f, PERCENT)
    }
}

private data class InferenceRun(val startMs: Long, val endMs: Long) {
    fun overlapMs(fromMs: Long, toMs: Long): Long =
        (minOf(endMs, toMs) - maxOf(startMs, fromMs)).coerceAtLeast(0L)
}

private const val WINDOW_MS = 60_000L
private const val PERCENT = 100f
