package app.framewell.render.visual

import app.framewell.render.OutputFormat

internal class VisualSettings(
    val motion: Motion,
    val timing: StageTiming,
    val plan: VisualPlan,
    val grade: GradeSettings,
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
        plan = plan.geometryOnly(),
        grade = GradeSettings.identity(),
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
