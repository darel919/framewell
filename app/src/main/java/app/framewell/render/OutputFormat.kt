package app.framewell.render

import app.framewell.model.Project
import app.framewell.model.Rate

internal data class OutputFormat(val width: Int, val height: Int, val frameRate: Rate) {
    companion object {
        fun of(project: Project, options: RenderOptions): OutputFormat {
            val limit = options.heightLimit
            val scale = if (limit != null && limit < project.height) limit.toDouble() / project.height else 1.0
            return OutputFormat(
                width = evenAtLeastTwo(project.width * scale),
                height = evenAtLeastTwo(project.height * scale),
                frameRate = options.exportFrameRate ?: Rate.whole(Math.round(project.frameRate).coerceAtLeast(1)),
            )
        }

        private fun evenAtLeastTwo(value: Double): Int = (Math.round(value / 2.0) * 2).coerceAtLeast(2L).toInt()
    }
}
