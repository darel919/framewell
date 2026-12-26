package app.framewell.playback

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.render.OutputFormat
import app.framewell.render.RenderOptions
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

internal data class LoadedComposition(val project: Project, val identity: JsonElement)

internal class PreviewContent(val project: Project, val options: RenderOptions) {
    val nativeVideo: Boolean = OpenGlPlayback.supports(project)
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
