package app.framewell.render

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.export.OutputSize
import app.framewell.model.Project
import app.framewell.model.Rate
import app.framewell.render.timeline.modelJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

@Serializable
private data class OutputRate(val rate: Rate, val nominal: Int, val overlayScale: Float)

internal data class OutputFormat(
    val width: Int,
    val height: Int,
    val frameRate: Rate,
    val nominalRate: Int,
    val overlayScale: Float,
) {
    companion object {
        fun of(project: Project, options: RenderOptions): OutputFormat {
            val size = scaledSize(project, options.heightLimit)
            val reply = outputRate(project, options, size.height)
            val rate = CoreJson.format.decodeFromJsonElement(OutputRate.serializer(), reply)
            return OutputFormat(
                width = size.width,
                height = size.height,
                frameRate = rate.rate,
                nominalRate = rate.nominal,
                overlayScale = rate.overlayScale,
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

        private fun outputRate(project: Project, options: RenderOptions, outputHeight: Int): JsonElement =
            renderCall("outputRate", project) {
                put("exportFrameRate", options.exportFrameRate?.let { modelJson(Rate.serializer(), it) } ?: JsonNull)
                put("outputHeight", outputHeight)
            }
    }
}
