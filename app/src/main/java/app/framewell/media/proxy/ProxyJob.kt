package app.framewell.media.proxy

import kotlinx.serialization.Serializable

@Serializable
internal data class ProxyJob(
    val mediaId: String,
    val name: String,
    val sourceUri: String,
    val projectDir: String,
    val durationUs: Long,
    val sourceHeight: Int,
    val frameRate: Double? = null,
    val attempts: Int = 0,
)
