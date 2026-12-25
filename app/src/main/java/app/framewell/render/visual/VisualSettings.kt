package app.framewell.render.visual

import app.framewell.model.ChromaKey
import app.framewell.model.FilmGrain
import app.framewell.model.GradeMask
import app.framewell.model.Transition
import app.framewell.render.OutputFormat

internal class VisualSettings(
    val motion: Motion,
    val timing: StageTiming,
    val chromaKey: ChromaKey?,
    val grade: GradeSettings,
    val mask: GradeMask?,
    val grain: FilmGrain?,
    val transition: Transition?,
    val output: OutputFormat,
    val adjustment: Boolean,
    val fade: (Long) -> Float,
    val opaque: Boolean,
    val clipId: String,
    val stageId: String,
    val straightInput: Boolean = false,
) {
    fun geometryOnly(): VisualSettings = VisualSettings(
        motion = motion,
        timing = timing,
        chromaKey = null,
        grade = GradeSettings.identity(),
        mask = null,
        grain = null,
        transition = null,
        output = output,
        adjustment = adjustment,
        fade = fade,
        opaque = opaque,
        clipId = clipId,
        stageId = GEOMETRY_ONLY_STAGE,
        straightInput = straightInput,
    )
}

internal const val GEOMETRY_ONLY_STAGE = "geometryOnly"
