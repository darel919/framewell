package app.framewell.media.proxy

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

@Serializable
internal data class ProxyJob(
    val mediaId: String,
    val name: String,
    val sourceUri: String,
    val projectDir: String,
    val durationUs: Long,
    val sourceHeight: Int,
    val selectedVideoTrackIndex: Int,
    val firstVideoTrackIndex: Int,
    val frameRate: Double? = null,
    val attempts: Int = 0,
    val sourceFingerprint: String = "",
    val sourceColour: JsonElement? = null,
)
