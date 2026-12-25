package app.framewell.device.response.cache

import app.framewell.device.deviceCall
import app.framewell.media.ThumbnailCache
import app.framewell.render.visual.GradeAssets
import kotlinx.serialization.Serializable

internal object CacheRelease {
    fun projectClosed() = release(ReleaseEvent.PROJECT_CLOSED)

    fun backgrounded() = release(ReleaseEvent.BACKGROUNDED)

    fun memoryTrimmed(trimLevel: Int) = release(ReleaseEvent.MEMORY_TRIM, trimLevel)

    private fun release(event: ReleaseEvent, trimLevel: Int = 0) {
        val retainedPercent = deviceCall<ReleaseRequest, Int>("cacheRelease", ReleaseRequest(event, trimLevel))
        ThumbnailCache.trimMemory(retainedPercent)
        GradeAssets.trimMemory(retainedPercent)
    }
}

@Serializable
internal enum class ReleaseEvent { PROJECT_CLOSED, BACKGROUNDED, MEMORY_TRIM }

@Serializable
internal class ReleaseRequest(val event: ReleaseEvent, val trimLevel: Int)
