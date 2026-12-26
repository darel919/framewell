package app.framewell.ui.viewer

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal enum class PreviewRange {
    @SerialName("sdr") Sdr,
    @SerialName("hdr") Hdr,
    @SerialName("toneMappedMixed") ToneMappedMixed,
    @SerialName("toneMappedSoftware") ToneMappedSoftware,
}

internal fun previewRange(project: Project, software: Boolean): PreviewRange = CoreJson.format.decodeFromJsonElement(
    PreviewRange.serializer(),
    askCore("render", "previewRange") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("software", software)
    },
)
