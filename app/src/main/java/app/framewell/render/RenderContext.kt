package app.framewell.render

import app.framewell.model.Project
import app.framewell.render.timeline.GapImageFiles

internal class RenderContext(
    val project: Project,
    val options: RenderOptions,
    val window: RenderWindow,
    val output: OutputFormat,
    val gapFiles: GapImageFiles,
) {
    companion object {
        fun of(project: Project, options: RenderOptions, gapFiles: GapImageFiles): RenderContext = RenderContext(
            project = project,
            options = options,
            window = RenderWindow.of(project, options),
            output = OutputFormat.of(project, options),
            gapFiles = gapFiles,
        )
    }
}
