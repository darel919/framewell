package app.framewell.render.timeline

import app.framewell.model.Clip
import app.framewell.model.Generator
import app.framewell.model.Media
import app.framewell.model.TextStyle

internal sealed interface Segment {
    val startUs: Long
    val endUs: Long
    val durationUs: Long get() = endUs - startUs
}

internal data class ClipSegment(
    override val startUs: Long,
    override val endUs: Long,
    val clip: Clip,
    val media: Media,
) : Segment

internal data class TitleSegment(
    override val startUs: Long,
    override val endUs: Long,
    val clip: Clip,
    val style: TextStyle,
) : Segment

internal data class GeneratorSegment(
    override val startUs: Long,
    override val endUs: Long,
    val clip: Clip,
    val generator: Generator,
) : Segment

internal data class GapSegment(
    override val startUs: Long,
    override val endUs: Long,
    val black: Boolean,
) : Segment
