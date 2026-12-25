package app.framewell.render

import app.framewell.model.Clip
import app.framewell.model.UnifiedTransition
import app.framewell.model.unifiedTransitions

internal fun fadeGain(timeUs: Long, durationUs: Long, fadeInUs: Long, fadeOutUs: Long): Float {
    val fadeIn = if (fadeInUs <= 0) 1f else incomingGain(timeUs, fadeInUs)
    val fadeOut = if (fadeOutUs <= 0) 1f else outgoingGain(timeUs, durationUs, fadeOutUs)
    return fadeIn * fadeOut
}

internal fun Clip.fadeGainAt(clipTimeUs: Long): Float =
    fadeEdges().fold(1f) { gain, edge -> gain * edgeGain(clipTimeUs, durationUs, edge) }

private fun Clip.fadeEdges(): List<UnifiedTransition> = copy(transitionIn = null, transitionOut = null).unifiedTransitions()

private fun edgeGain(timeUs: Long, clipDurationUs: Long, edge: UnifiedTransition): Float =
    if (edge.outgoing) {
        outgoingGain(timeUs, clipDurationUs, edge.durationUs)
    } else {
        incomingGain(timeUs, edge.durationUs)
    }

private fun incomingGain(timeUs: Long, fadeUs: Long): Float = (timeUs.toFloat() / fadeUs).coerceIn(0f, 1f)

private fun outgoingGain(timeUs: Long, clipDurationUs: Long, fadeUs: Long): Float =
    ((clipDurationUs - timeUs).toFloat() / fadeUs).coerceIn(0f, 1f)
