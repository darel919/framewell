package app.framewell.media.source

import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SourceReachabilityTest {
    @Test
    fun readThatBlocksPastTheTimeoutMarksTheSourceOffline() = runBlocking {
        val release = CountDownLatch(1)
        val started = System.nanoTime()
        try {
            val online = SourceReachability.isReadable("blocked-source") { release.await(10, TimeUnit.SECONDS) }
            val elapsedMs = (System.nanoTime() - started) / 1_000_000L
            assertFalse(online)
            assertTrue("returned after $elapsedMs ms", elapsedMs in 3_000L until 10_000L)
        } finally {
            release.countDown()
        }
    }

    @Test
    fun readThatCompletesInTimeKeepsTheSourceOnline() = runBlocking {
        assertTrue(SourceReachability.isReadable("responsive-source") { true })
    }

    @Test
    fun readThatThrowsDoesNotLeaveTheSourceStuckOffline() = runBlocking {
        assertFalse(SourceReachability.isReadable("throwing-source") { error("The card detached.") })
        assertTrue(SourceReachability.isReadable("throwing-source") { true })
    }
}
