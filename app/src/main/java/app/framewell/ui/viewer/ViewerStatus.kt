package app.framewell.ui.viewer

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.render.visual.GlTextures
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

@Serializable
internal enum class SequenceMaster {
    @SerialName("sdr") Sdr,
    @SerialName("pq") Pq,
    @SerialName("hlg") Hlg,
    @SerialName("unresolved") Unresolved,
}

@Serializable
internal enum class ViewingTransform {
    @SerialName("sdr") Sdr,
    @SerialName("hdrPreview") HdrPreview,
    @SerialName("sdrSimulation") SdrSimulation,
    @SerialName("approximate") Approximate,
    @SerialName("provisional") Provisional,
    @SerialName("source") Source,
}

@Serializable
internal enum class ViewerReason {
    @SerialName("hdrClipsMapped") HdrClipsMapped,
    @SerialName("softwareRenderer") SoftwareRenderer,
    @SerialName("sdrOutput") SdrOutput,
    @SerialName("displayUnreported") DisplayUnreported,
    @SerialName("displayNotHdr") DisplayNotHdr,
    @SerialName("windowNotHdr") WindowNotHdr,
    @SerialName("surfaceUnconfirmed") SurfaceUnconfirmed,
}

@Serializable
internal data class ViewerStatus(
    val master: SequenceMaster,
    val transform: ViewingTransform,
    val reason: ViewerReason? = null,
    val wantsHdrWindow: Boolean = false,
    val proxy: Boolean = false,
    val gradeUnavailable: Boolean = false,
    val gradeLutEightBit: Boolean = false,
    val decoder: DecoderVerdict = DecoderVerdict.NotNeeded,
)

@Serializable
data class DisplayFacts(
    val hdrTypes: List<Int>? = null,
    val windowHdr: Boolean = false,
    val surfaceHdr: Boolean = false,
)

internal data class ViewerInput(
    val software: Boolean = false,
    val display: DisplayFacts = DisplayFacts(),
    val proxies: Boolean = false,
    val gradeUnavailable: Boolean = false,
    val source: Boolean = false,
    val media3: Boolean = false,
)

@Serializable
private data class RouteReply(val viewer: ViewerStatus)

internal fun viewerStatus(project: Project, input: ViewerInput, lutEightBit: Boolean): ViewerStatus {
    val reply = askCore("render", "rendererEffective") {
        put("renderer", CoreJson.format.encodeToJsonElement(Renderer.serializer(), project.renderer))
        put(
            "viewer",
            buildJsonObject {
                put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
                put("software", input.software)
                put("proxies", input.proxies)
                put("gradeUnavailable", input.gradeUnavailable)
                put("source", input.source)
                put("media3", input.media3)
                put("media3LutEightBit", lutEightBit)
                put("display", CoreJson.format.encodeToJsonElement(DisplayFacts.serializer(), input.display))
            },
        )
    }
    val status = CoreJson.format.decodeFromJsonElement(RouteReply.serializer(), reply).viewer
    val decoder = if (input.source) DecoderVerdict.NotNeeded else decoderVerdict(project)
    return status.copy(decoder = decoder)
}

@Composable
internal fun rememberViewerStatus(project: Project, input: ViewerInput): ViewerStatus {
    val lutEightBit by GlTextures.lutEightBitFallback.collectAsStateWithLifecycle()
    return remember(project, input, lutEightBit) { viewerStatus(project, input, lutEightBit) }
}
