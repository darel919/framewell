package app.framewell.ui.viewer

import app.framewell.model.Clip

fun Clip.covers(timelineUs: Long): Boolean = timelineUs >= startUs && timelineUs < endUs

fun Clip.sourceTimeAt(timelineUs: Long): Long {
    val local = (timelineUs - startUs).coerceIn(0L, durationUs)
    return sourceInUs + (local * speed).toLong()
}
