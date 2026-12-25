package app.framewell.render

import app.framewell.model.Clip

internal fun fadeGain(timeUs: Long, durationUs: Long, fadeInUs: Long, fadeOutUs: Long): Float {
    val fadeIn = if (fadeInUs <= 0) 1f else incomingGain(timeUs, fadeInUs)
    val fadeOut = if (fadeOutUs <= 0) 1f else outgoingGain(timeUs, durationUs, fadeOutUs)
    return fadeIn * fadeOut
}

internal fun Clip.fadeGainAt(clipTimeUs: Long): Float = fadeGain(clipTimeUs, durationUs, fadeInUs, fadeOutUs)

private fun incomingGain(timeUs: Long, fadeUs: Long): Float = (timeUs.toFloat() / fadeUs).coerceIn(0f, 1f)

private fun outgoingGain(timeUs: Long, clipDurationUs: Long, fadeUs: Long): Float =
    ((clipDurationUs - timeUs).toFloat() / fadeUs).coerceIn(0f, 1f)
