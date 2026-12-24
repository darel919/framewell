package app.framewell.render.visual

import app.framewell.model.ChromaKey
import app.framewell.model.Clip
import app.framewell.model.Transform
import app.framewell.render.RenderContext

internal class StageSettings(private val context: RenderContext, private val assets: GradeAssets) {
    fun clip(clip: Clip): VisualSettings {
        val disabled = context.options.disableEffects
        return VisualSettings(
            motion = Motion(clip.transform, clip.keyframes),
            timing = StageTiming(context.window.startUs, clip.startUs, activeSpan = null),
            chromaKey = if (disabled) null else checkedKey(clip.chromaKey),
            grade = if (disabled) GradeSettings.identity() else grade(clip),
            grain = if (disabled) null else clip.filmGrain,
            transition = if (disabled) null else clip.transitionIn,
            output = context.output,
            adjustment = false,
        )
    }

    fun adjustment(clip: Clip): VisualSettings = VisualSettings(
        motion = opacityMotion(clip),
        timing = StageTiming(context.window.startUs, clip.startUs, TimeSpan(clip.startUs, clip.endUs)),
        chromaKey = null,
        grade = grade(clip),
        grain = clip.filmGrain,
        transition = null,
        output = context.output,
        adjustment = true,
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
