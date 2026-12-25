package app.framewell.device.response.cache

internal object IdleCacheRelease {
    private const val IDLE_RELEASE_AFTER_MS = 60_000L

    fun shouldReleaseIdle(lastEditAgeMs: Long): Boolean = lastEditAgeMs >= IDLE_RELEASE_AFTER_MS
}
