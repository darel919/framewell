package app.framewell.export

import kotlinx.coroutines.async
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MissingSourceGateTest {
    private val clip = PendingSource("clip.mov", "content://reel/clip.mov")

    @Test
    fun blockedExportResumesOnItsOwnWhenTheMissingSourceReturns() {
        runBlocking {
            val offline = MutableStateFlow(setOf(clip.uri))
            val gate = MissingSourceGate { offline }
            var resumed = false
            val waiting = launch {
                gate.awaitReturn(listOf(clip))
                resumed = true
            }
            yield()
            assertFalse(resumed)

            offline.value = emptySet()
            waiting.join()
            assertTrue(resumed)
        }
    }

    @Test
    fun sourceThatDropsDuringRenderCancelsTheWorkAndIsReported() {
        runBlocking {
            val offline = MutableStateFlow(emptySet<String>())
            val gate = MissingSourceGate { offline }
            val rendering = async { gate.runUnlessLost(listOf(clip)) { awaitCancellation() } }
            yield()

            offline.value = setOf(clip.uri)
            assertEquals(listOf(clip), rendering.await())
        }
    }
}
