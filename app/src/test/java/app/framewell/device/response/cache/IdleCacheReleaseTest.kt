package app.framewell.device.response.cache

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class IdleCacheReleaseTest {
    @Test
    fun cacheIsReleasedOnlyOnceTheLastEditIsSixtySecondsOld() {
        assertFalse(IdleCacheRelease.shouldReleaseIdle(0L))
        assertFalse(IdleCacheRelease.shouldReleaseIdle(59_999L))
        assertTrue(IdleCacheRelease.shouldReleaseIdle(60_000L))
        assertTrue(IdleCacheRelease.shouldReleaseIdle(600_000L))
    }
}
