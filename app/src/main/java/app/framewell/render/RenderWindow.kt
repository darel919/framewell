package app.framewell.render

import app.framewell.model.Project

internal data class RenderWindow(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs

    companion object {
        fun of(project: Project, options: RenderOptions): RenderWindow {
            val frameUs = frameDurationUs(project)
            val total = maxOf(project.durationUs, frameUs)
            val start = options.startUs.coerceIn(0L, total - frameUs)
            val end = (options.endUs ?: total).coerceIn(start + frameUs, total)
            return RenderWindow(start, end)
        }

        private fun frameDurationUs(project: Project): Long =
            (1_000_000.0 / project.frameRate.toDouble()).toLong().coerceAtLeast(1L)
    }
}
