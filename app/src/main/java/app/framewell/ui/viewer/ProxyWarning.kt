package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.proxy.ProxyVerdict
import app.framewell.model.Project
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

@Serializable
enum class ProxyState {
    @SerialName("usable") Usable,
    @SerialName("needsRelink") NeedsRelink,
    @SerialName("needsRegenerate") NeedsRegenerate,
}

@Serializable
data class ProxyStatus(val status: ProxyState, val cause: String? = null)

@Serializable
data class ProxyWarningSpan(
    val mediaId: String,
    val startUs: Long,
    val endUs: Long,
    val status: ProxyStatus,
)

@Serializable
data class ProxyWarnings(
    val media: Map<String, ProxyStatus> = emptyMap(),
    val spans: List<ProxyWarningSpan> = emptyList(),
)

internal fun loadProxyWarnings(project: Project, verdicts: Map<String, ProxyVerdict>): ProxyWarnings {
    val reply = askCore("media", "proxyWarnings") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put(
            "verdicts",
            buildJsonObject {
                verdicts.forEach { (mediaId, verdict) ->
                    put(mediaId, CoreJson.format.encodeToJsonElement(ProxyVerdict.serializer(), verdict))
                }
            },
        )
    }
    return CoreJson.format.decodeFromJsonElement(ProxyWarnings.serializer(), reply)
}

internal fun proxyWarningAt(spans: List<ProxyWarningSpan>, playheadUs: Long): ProxyStatus? =
    spans.firstOrNull { playheadUs >= it.startUs && playheadUs < it.endUs }?.status

@StringRes
internal fun proxyWarningLabel(status: ProxyStatus?): Int? = when (status?.status) {
    null, ProxyState.Usable -> null
    ProxyState.NeedsRelink -> R.string.viewer_source_offline
    ProxyState.NeedsRegenerate -> proxyReasonLabel(status?.cause.orEmpty())
}
