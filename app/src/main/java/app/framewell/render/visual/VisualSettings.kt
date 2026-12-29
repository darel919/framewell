package app.framewell.render.visual

import app.framewell.model.Clip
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
    val clip: Clip,
    val stageId: String,
    private val geometryPlan: Lazy<VisualPlan>,
    val spaces: WorkingSpaces,
    val straightInput: Boolean = false,
    val intent: RenderIntent = RenderIntent.interactive,
    val gradeSession: Long?,
) {
    fun geometryOnly(): VisualSettings {
        val geometry = geometryPlan.value
        return VisualSettings(
            motion = motion,
            timing = timing,
            plan = geometry,
            grade = if (geometry.grade) grade else GradeSettings.identity(),
            output = output,
            adjustment = adjustment,
            fade = fade,
            opaque = opaque,
            clip = clip,
            stageId = GEOMETRY_ONLY_STAGE,
            geometryPlan = lazyOf(geometry),
            spaces = spaces,
            straightInput = straightInput,
            intent = intent,
            gradeSession = gradeSession,
        )
    }
}

enum class RenderIntent(val substitutes: Boolean) {
    interactive(substitutes = true),
    diagnostic(substitutes = false),
    export(substitutes = false),
}

internal const val GEOMETRY_ONLY_STAGE = "geometryOnly"
