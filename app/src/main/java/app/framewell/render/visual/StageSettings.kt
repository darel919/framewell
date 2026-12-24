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
            transition = if (disabled) null else clip.transitionIn,
            output = context.output,
        )
    }

    fun adjustment(clip: Clip): VisualSettings = VisualSettings(
        motion = Motion(Transform(), emptyMap()),
        timing = StageTiming(context.window.startUs, clip.startUs, TimeSpan(clip.startUs, clip.endUs)),
        chromaKey = null,
        grade = grade(clip),
        transition = null,
        output = context.output,
    )

    private fun grade(clip: Clip): GradeSettings = GradeSettings.from(
        color = clip.color,
        lut = assets.lut(clip.lutPath),
        curve = assets.curve(clip.color.curve),
    )

    private fun checkedKey(key: ChromaKey?): ChromaKey? = key?.also {
        require(it.color.size == 3) { "Chroma key color needs RGB components" }
    }
}
