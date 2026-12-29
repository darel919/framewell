package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Transform
import app.framewell.render.RenderContext
import app.framewell.render.fadeGainAt
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal const val PROGRAM_STAGE = "program"
internal const val CLIP_VISUAL_STAGE = "clipVisual"
internal const val ADJUSTMENT_VISUAL_STAGE = "adjustmentVisual"

internal class StageSettings(
    private val context: RenderContext,
    private val assets: GradeAssets,
    private val opaque: Boolean,
    private val intent: RenderIntent = RenderIntent.interactive,
    private val gradeSession: Long?,
) {
    private val unfaded: (Long) -> Float = { 1f }

    fun clip(clip: Clip): VisualSettings {
        val disabled = context.options.disableEffects
        val clipPlan = plan(clip, effects = !disabled, adjustment = false)
        return VisualSettings(
            motion = if (disabled) Motion(Transform(), emptyMap()) else Motion(clip.transform, clip.keyframes),
            timing = StageTiming(context.window.startUs, clip.startUs, activeSpan = null),
            plan = clipPlan,
            grade = gradeFor(clip, clipPlan),
            output = context.output,
            adjustment = false,
            fade = if (disabled) unfaded else clip::fadeGainAt,
            opaque = opaque,
            clip = clip,
            stageId = CLIP_VISUAL_STAGE,
            geometryPlan = geometryPlan(clip, adjustment = false),
            spaces = WorkingSpaces.of(context.project, clip),
            intent = intent,
            gradeSession = gradeSession,
        )
    }

    fun adjustment(clip: Clip, straightInput: Boolean): VisualSettings {
        val adjustmentPlan = plan(clip, effects = true, adjustment = true)
        return VisualSettings(
            straightInput = straightInput,
            motion = opacityMotion(clip),
            timing = StageTiming(context.window.startUs, clip.startUs, TimeSpan(clip.startUs, clip.endUs)),
            plan = adjustmentPlan,
            grade = gradeFor(clip, adjustmentPlan),
            output = context.output,
            adjustment = true,
            fade = clip::fadeGainAt,
            opaque = opaque,
            clip = clip,
            stageId = ADJUSTMENT_VISUAL_STAGE,
            geometryPlan = geometryPlan(clip, adjustment = true),
            spaces = WorkingSpaces.of(context.project, clip),
            intent = intent,
            gradeSession = gradeSession,
        )
    }

    private fun geometryPlan(clip: Clip, adjustment: Boolean): Lazy<VisualPlan> =
        lazy { plan(clip, effects = false, adjustment = adjustment) }

    private fun plan(clip: Clip, effects: Boolean, adjustment: Boolean): VisualPlan = clipVisualPlan(
        clip = clip,
        outputWidth = context.output.width,
        outputHeight = context.output.height,
        effects = effects,
        adjustment = adjustment,
        opaque = opaque,
        held = context.project.held,
    )

    private fun gradeFor(clip: Clip, plan: VisualPlan): GradeSettings =
        if (plan.grade) grade(clip) else GradeSettings.identity()

    private fun opacityMotion(clip: Clip): Motion = Motion(
        Transform(opacity = clip.transform.opacity),
        clip.keyframes.filterKeys { it == Animatable.OPACITY.key },
    )

    private fun grade(clip: Clip): GradeSettings = GradeSettings.from(
        color = clip.color,
        lut = assets.lut(clip.lutPath),
        lutKind = clip.lutKind,
        lutIntensity = clip.lutIntensity,
        curve = assets.curve(clip.color.curve),
    )
}

internal class WorkingSpaces(val sdr: String, val hdr: String) {
    companion object {
        fun of(project: Project, clip: Clip): WorkingSpaces {
            val spaces = askCore("render", "workingSpaces") {
                put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
                put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
            }.jsonObject
            return WorkingSpaces(
                sdr = spaces.getValue("sdr").jsonPrimitive.content,
                hdr = spaces.getValue("hdr").jsonPrimitive.content,
            )
        }
    }
}

internal fun sdrWorkingSpace(): String = askCore("render", "sdrWorkingSpace") {}.jsonPrimitive.content
