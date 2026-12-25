package app.framewell.render.visual

import app.framewell.model.Clip
import app.framewell.model.Transform
import app.framewell.render.RenderContext
import app.framewell.render.fadeGainAt

internal const val CLIP_VISUAL_STAGE = "clipVisual"
internal const val ADJUSTMENT_VISUAL_STAGE = "adjustmentVisual"

internal class StageSettings(
    private val context: RenderContext,
    private val assets: GradeAssets,
    private val opaque: Boolean,
) {
    private val unfaded: (Long) -> Float = { 1f }

    fun clip(clip: Clip): VisualSettings {
        val disabled = context.options.disableEffects
        return VisualSettings(
            motion = if (disabled) Motion(Transform(), emptyMap()) else Motion(clip.transform, clip.keyframes),
            timing = StageTiming(context.window.startUs, clip.startUs, activeSpan = null),
            plan = plan(clip, effects = !disabled, adjustment = false),
            grade = if (disabled) GradeSettings.identity() else grade(clip),
            output = context.output,
            adjustment = false,
            fade = if (disabled) unfaded else clip::fadeGainAt,
            opaque = opaque,
            clipId = clip.id,
            stageId = CLIP_VISUAL_STAGE,
        )
    }

    fun adjustment(clip: Clip, straightInput: Boolean): VisualSettings = VisualSettings(
        straightInput = straightInput,
        motion = opacityMotion(clip),
        timing = StageTiming(context.window.startUs, clip.startUs, TimeSpan(clip.startUs, clip.endUs)),
        plan = plan(clip, effects = true, adjustment = true),
        grade = grade(clip),
        output = context.output,
        adjustment = true,
        fade = clip::fadeGainAt,
        opaque = opaque,
        clipId = clip.id,
        stageId = ADJUSTMENT_VISUAL_STAGE,
    )

    private fun plan(clip: Clip, effects: Boolean, adjustment: Boolean): VisualPlan = clipVisualPlan(
        clip = clip,
        outputWidth = context.output.width,
        outputHeight = context.output.height,
        effects = effects,
        adjustment = adjustment,
        exporting = context.options.exportFrameRate != null,
        opaque = opaque,
    )

    private fun opacityMotion(clip: Clip): Motion = Motion(
        Transform(opacity = clip.transform.opacity),
        clip.keyframes.filterKeys { it == Animatable.OPACITY.key },
    )

    private fun grade(clip: Clip): GradeSettings = GradeSettings.from(
        color = clip.color,
        lut = assets.lut(clip.lutPath),
        lutIntensity = clip.lutIntensity,
        curve = assets.curve(clip.color.curve),
    )
}
