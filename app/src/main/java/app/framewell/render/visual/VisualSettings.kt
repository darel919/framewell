package app.framewell.render.visual

import app.framewell.model.ChromaKey
import app.framewell.model.Transition
import app.framewell.render.OutputFormat

internal class VisualSettings(
    val motion: Motion,
    val timing: StageTiming,
    val chromaKey: ChromaKey?,
    val grade: GradeSettings,
    val transition: Transition?,
    val output: OutputFormat,
)
