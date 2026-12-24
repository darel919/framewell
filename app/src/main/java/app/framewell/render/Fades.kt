package app.framewell.render

import app.framewell.model.Clip

internal fun fadeGain(timeUs: Long, durationUs: Long, fadeInUs: Long, fadeOutUs: Long): Float {
    val fadeIn = if (fadeInUs <= 0) 1f else (timeUs.toFloat() / fadeInUs).coerceIn(0f, 1f)
    val fadeOut = if (fadeOutUs <= 0) 1f else ((durationUs - timeUs).toFloat() / fadeOutUs).coerceIn(0f, 1f)
    return fadeIn * fadeOut
}

internal fun Clip.fadeGainAt(clipTimeUs: Long): Float = fadeGain(clipTimeUs, durationUs, fadeInUs, fadeOutUs)
