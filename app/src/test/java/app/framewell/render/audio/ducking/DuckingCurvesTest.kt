package app.framewell.render.audio.ducking

import java.util.concurrent.CompletableFuture
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test

class DuckingCurvesTest {
    private val silence = DuckingWindow.SILENCE_DB

    @Test
    fun narrationMapsOnlyWhileItPlaysAndLeavesSilenceGaps() {
        val first = source(startUs = 500_000L, endUs = 1_000_000L)
        val second = source(startUs = 2_000_000L, endUs = 4_000_000L)
        val db = DuckingTimeline.sourceDb(
            sources = listOf(first, second),
            envelopes = listOf(FloatArray(50) { -10f }, FloatArray(200) { -30f }),
            durationUs = 3_000_000L,
        )
        assertEquals(300, db.size)
        assertArrayEquals(FloatArray(50) { silence }, db.copyOfRange(0, 50), 0f)
        assertArrayEquals(FloatArray(50) { -10f }, db.copyOfRange(50, 100), 0f)
        assertArrayEquals(FloatArray(100) { silence }, db.copyOfRange(100, 200), 0f)
        assertArrayEquals(FloatArray(100) { -30f }, db.copyOfRange(200, 300), 0f)
    }

    @Test
    fun sourceOffsetAndSpeedSelectTheEnvelopeAndStopAtItsEnd() {
        val clip = source(startUs = 0L, endUs = 1_000_000L, sourceInUs = 500_000L, speed = 2f)
        val db = DuckingTimeline.sourceDb(
            sources = listOf(clip),
            envelopes = listOf(FloatArray(200) { it.toFloat() }),
            durationUs = 1_000_000L,
        )
        assertArrayEquals(FloatArray(75) { 50f + 2 * it }, db.copyOfRange(0, 75), 0f)
        assertArrayEquals(FloatArray(25) { silence }, db.copyOfRange(75, 100), 0f)
    }

    @Test
    fun gainFollowsTheCurveAndInterpolatesBetweenWindows() {
        val curve = CompletableFuture.completedFuture(floatArrayOf(1f, 0.5f, 0.25f))
        val samples = FloatArray(10) { 1f }
        DuckingGain(curve, originUs = 0L, awaitCurve = true).apply(samples, 5, 0L, 200)
        assertArrayEquals(floatArrayOf(1f, 0.75f, 0.5f, 0.375f, 0.25f), leftChannel(samples, 5), 0f)
    }

    @Test
    fun pendingCurveLeavesAudioUnducked() {
        val samples = FloatArray(4) { 1f }
        DuckingGain(CompletableFuture(), originUs = 0L, awaitCurve = false).apply(samples, 2, 0L, 100)
        assertArrayEquals(FloatArray(4) { 1f }, samples, 0f)
    }

    @Test
    fun audioPastTheCurveEndStaysAtUnity() {
        val curve = CompletableFuture.completedFuture(floatArrayOf(0.5f))
        val samples = FloatArray(4) { 1f }
        DuckingGain(curve, originUs = 0L, awaitCurve = true).apply(samples, 2, 0L, 100)
        assertArrayEquals(floatArrayOf(0.5f, 1f), leftChannel(samples, 2), 0f)
    }

    private fun source(
        startUs: Long,
        endUs: Long,
        sourceInUs: Long = 0L,
        speed: Float = 1f,
    ) = TimedSource(
        uri = "narration.m4a",
        identity = "edge",
        startUs = startUs,
        endUs = endUs,
        sourceInUs = sourceInUs,
        speed = speed,
    )

    private fun leftChannel(interleaved: FloatArray, frames: Int): FloatArray =
        FloatArray(frames) { interleaved[it * 2] }
}
