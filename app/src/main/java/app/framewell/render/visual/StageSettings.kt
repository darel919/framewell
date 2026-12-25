package app.framewell.render.visual

import app.framewell.model.ChromaKey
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
            chromaKey = if (disabled) null else checkedKey(clip.chromaKey),
            grade = if (disabled) GradeSettings.identity() else grade(clip),
            mask = if (disabled) null else clip.mask,
            grain = if (disabled) null else clip.filmGrain,
            transition = if (disabled) null else clip.transitionIn,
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
        chromaKey = null,
        grade = grade(clip),
        mask = clip.mask,
        grain = clip.filmGrain,
        transition = null,
        output = context.output,
        adjustment = true,
        fade = clip::fadeGainAt,
        opaque = opaque,
        clipId = clip.id,
        stageId = ADJUSTMENT_VISUAL_STAGE,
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

    private fun checkedKey(key: ChromaKey?): ChromaKey? = key?.also {
        require(it.color.size == 3) { "Chroma key color needs RGB components" }
    }
}
