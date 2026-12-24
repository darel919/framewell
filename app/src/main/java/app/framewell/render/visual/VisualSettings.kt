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
    val straightInput: Boolean = false,
)
