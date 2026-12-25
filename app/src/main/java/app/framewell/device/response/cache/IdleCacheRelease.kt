package app.framewell.device.response.cache

import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

internal object IdleCacheRelease {
    fun shouldReleaseIdle(lastEditAgeMs: Long): Boolean =
        deviceCall<IdleRequest, Boolean>("idleCacheRelease", IdleRequest(lastEditAgeMs))
}

@Serializable
internal class IdleRequest(val lastEditAgeMs: Long)
