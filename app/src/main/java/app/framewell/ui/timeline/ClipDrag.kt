package app.framewell.ui.timeline

import app.framewell.engine.Edge
import app.framewell.model.Clip

internal const val MIN_CLIP_US = 10_000L

sealed interface ClipDrag {
    val clipId: String
    val group: Set<String>

    data class Move(
        override val clipId: String,
        override val group: Set<String>,
        val deltaUs: Long,
        val trackId: String,
    ) : ClipDrag

    data class Trim(
        override val clipId: String,
        override val group: Set<String>,
        val edge: Edge,
        val deltaUs: Long,
    ) : ClipDrag

    data class Slip(
        override val clipId: String,
        override val group: Set<String>,
        val deltaUs: Long,
    ) : ClipDrag

    data class Slide(
        override val clipId: String,
        override val group: Set<String>,
        val deltaUs: Long,
        val leftIds: Set<String>,
        val rightIds: Set<String>,
    ) : ClipDrag
}

data class ClipFrame(val trackId: String, val startUs: Long, val durationUs: Long, val sourceInUs: Long)

fun clipFrame(clip: Clip, trackId: String, drag: ClipDrag?): ClipFrame {
    val base = ClipFrame(trackId, clip.startUs, clip.durationUs, clip.sourceInUs)
    if (drag is ClipDrag.Slide && clip.id !in drag.group) return neighbourFrame(clip, base, drag)
    if (drag == null || clip.id !in drag.group) return base
    return when (drag) {
        is ClipDrag.Move -> base.copy(
            trackId = if (clip.id == drag.clipId) drag.trackId else trackId,
            startUs = (clip.startUs + drag.deltaUs).coerceAtLeast(0L),
        )
        is ClipDrag.Trim -> trimFrame(clip, base, drag)
        is ClipDrag.Slip -> base.copy(sourceInUs = slippedSource(clip, drag.deltaUs))
        is ClipDrag.Slide -> base.copy(startUs = clip.startUs + drag.deltaUs)
    }
}

private fun trimFrame(clip: Clip, base: ClipFrame, drag: ClipDrag.Trim): ClipFrame = when (drag.edge) {
    Edge.start -> {
        val delta = drag.deltaUs.coerceAtLeast(-clip.startUs).coerceAtMost(clip.durationUs - MIN_CLIP_US)
        base.copy(
            startUs = clip.startUs + delta,
            durationUs = clip.durationUs - delta,
            sourceInUs = slippedSource(clip, delta),
        )
    }
    Edge.end -> base.copy(durationUs = (clip.durationUs + drag.deltaUs).coerceAtLeast(MIN_CLIP_US))
}

private fun neighbourFrame(clip: Clip, base: ClipFrame, drag: ClipDrag.Slide): ClipFrame = when (clip.id) {
    in drag.leftIds -> base.copy(durationUs = clip.durationUs + drag.deltaUs)
    in drag.rightIds -> base.copy(
        startUs = clip.startUs + drag.deltaUs,
        durationUs = clip.durationUs - drag.deltaUs,
        sourceInUs = slippedSource(clip, drag.deltaUs),
    )
    else -> base
}

private fun slippedSource(clip: Clip, deltaUs: Long): Long =
    (clip.sourceInUs + (deltaUs * clip.speed).toLong()).coerceAtLeast(0L)
