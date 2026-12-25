package app.framewell.render

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.export.OutputSize
import app.framewell.model.Project
import app.framewell.model.Rate
import kotlinx.serialization.json.put

internal data class OutputFormat(val width: Int, val height: Int, val frameRate: Rate) {
    companion object {
        fun of(project: Project, options: RenderOptions): OutputFormat {
            val size = scaledSize(project, options.heightLimit)
            return OutputFormat(
                width = size.width,
                height = size.height,
                frameRate = options.exportFrameRate ?: Rate.whole(Math.round(project.frameRate).coerceAtLeast(1)),
            )
        }

        private fun scaledSize(project: Project, heightLimit: Int?): OutputSize {
            val data = askCore("export", "scaledSize") {
                put("sourceWidth", project.width)
                put("sourceHeight", project.height)
                put("heightLimit", heightLimit)
            }
            return CoreJson.format.decodeFromJsonElement(OutputSize.serializer(), data)
        }
    }
}
