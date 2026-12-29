package app.framewell.playback

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.Rate
import app.framewell.render.OutputFormat
import app.framewell.render.RenderOptions
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal data class LoadedComposition(val project: Project, val identity: JsonElement)

@Serializable
internal data class ExternalSoftwareDecision(val supported: Boolean, val reason: String? = null)

internal class PreviewContent(val project: Project, val options: RenderOptions) {
    val nativeVideo: Boolean = OpenGlPlayback.supports(project)
    val externalSoftwareDecision: ExternalSoftwareDecision by lazy {
        CoreJson.format.decodeFromJsonElement(
            ExternalSoftwareDecision.serializer(),
            askCore("render", "externalSoftwarePreview") {
                put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
                put("forceFullEffects", options.disableEffects)
            },
        )
    }
    val externalProgramIdentity: JsonElement by lazy {
        buildJsonObject {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
            put("useProxies", options.useProxies)
            put("heightLimit", options.heightLimit)
            put("disableEffects", options.disableEffects)
            put("startUs", options.startUs)
            put("endUs", options.endUs)
            put("includeAudio", options.includeAudio)
            put("includeVideo", options.includeVideo)
            put(
                "exportFrameRate",
                options.exportFrameRate?.let { CoreJson.format.encodeToJsonElement(Rate.serializer(), it) } ?: JsonNull,
            )
            put("awaitDucking", options.awaitDucking)
            put("intent", options.intent.name)
        }
    }

    val nativeAudio: Boolean by lazy { engineMixesAudio(project) }

    fun loadIdentity(): LoadedComposition {
        val format = OutputFormat.of(project, options)
        val identity = askCore("render", "loadIdentity") {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
            put("useProxies", options.useProxies)
            put("disableEffects", options.disableEffects)
            put("outputWidth", format.width)
            put("outputHeight", format.height)
        }
        return LoadedComposition(project, identity)
    }
}
