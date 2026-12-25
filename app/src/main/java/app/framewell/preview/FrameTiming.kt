package app.framewell.preview

import kotlin.math.roundToInt

private const val BELOW_TIMELINE_TOLERANCE_FPS = 1.5f

data class FrameTiming(
    val realtimeFps: Float?,
    val droppedFrames: Int,
) {
    val dropping: Boolean get() = droppedFrames > 0

    fun belowTimeline(timelineFps: Float): Boolean =
        realtimeFps?.let { it < timelineFps - BELOW_TIMELINE_TOLERANCE_FPS } ?: false
}

fun measureFrameTiming(frameTimesMs: List<Long>, previewFps: Float): FrameTiming {
    require(previewFps > 0f) { "preview frame rate must be positive" }
    val spanMs = if (frameTimesMs.size < 2) 0L else frameTimesMs.last() - frameTimesMs.first()
    val realtimeFps = if (spanMs > 0L) (frameTimesMs.size - 1) * 1000f / spanMs else null
    val intervalMs = 1000f / previewFps
    val dropped = frameTimesMs.zipWithNext().sumOf { (previous, current) ->
        missedFrames((current - previous) / intervalMs)
    }
    return FrameTiming(realtimeFps, dropped)
}

private fun missedFrames(intervalsElapsed: Float): Int = (intervalsElapsed.roundToInt() - 1).coerceAtLeast(0)
