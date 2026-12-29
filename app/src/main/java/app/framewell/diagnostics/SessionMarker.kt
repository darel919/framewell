package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
internal data class SessionMarker(
    val sessionId: String,
    val pid: Int,
    val startedAt: Long,
    val clean: Boolean,
)
