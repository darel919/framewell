package app.framewell.device

import kotlinx.serialization.Serializable

data class StorageUsage(
    val proxyBytes: Long,
    val thumbnailBytes: Long,
    val waveformBytes: Long,
    val projectBytes: Long,
    val exportTempBytes: Long,
    val availableBytes: Long,
) {
    val cacheBytes: Long get() = proxyBytes + thumbnailBytes + waveformBytes
    val lowStorage: Boolean get() = availableBytes < LOW_STORAGE_BYTES

    companion object {
        const val LOW_STORAGE_BYTES = 1024L * 1024 * 1024
    }
}

@Serializable
data class ProxyCandidate(val mediaId: String, val bytes: Long)

data class CleanupReport(
    val deletedBytes: Long,
    val proxyCandidates: List<ProxyCandidate>,
    val unreadableProjects: Int,
)
