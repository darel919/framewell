package app.framewell.audio.analysis

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

private const val HOP_US = 20_000L
private const val FRAMES = 1_000
private const val DURATION_US = 20_000_000L

class AudioSyncTest {
    @Test
    fun recoversKnownOffsetOfTheSameSoundOnAnotherClip() {
        val random = Random(SEED)
        val sound = FloatArray(FRAMES) { random.nextFloat() }
        val delayFrames = 125
        val delayed = FloatArray(FRAMES) { index -> if (index < delayFrames) random.nextFloat() else sound[index - delayFrames] }
        val reference = AudioEnvelope(startUs = 0L, durationUs = DURATION_US, hopUs = HOP_US, values = sound)
        val target = AudioEnvelope(startUs = 0L, durationUs = DURATION_US, hopUs = HOP_US, values = delayed)

        val aligned = estimateSync(reference, target, maxLagUs = 10_000_000L) as SyncResult.Aligned

        assertEquals(-2_500_000L, aligned.shiftUs)
        assertTrue(aligned.confidence > 0.5f)
    }

    @Test
    fun refusesToPickOneOfTheIdenticalBeatsOfAPeriodicSound() {
        val pulses = FloatArray(FRAMES) { index -> if (index % 25 == 0) 1f else 0f }
        val reference = AudioEnvelope(startUs = 0L, durationUs = DURATION_US, hopUs = HOP_US, values = pulses)
        val target = AudioEnvelope(startUs = 0L, durationUs = DURATION_US, hopUs = HOP_US, values = pulses.copyOf())

        val result = estimateSync(reference, target, maxLagUs = 10_000_000L)

        assertEquals(SyncResult.Refused(SyncRefusal.Ambiguous), result)
    }

    @Test
    fun refusesWhenOneClipHasNoSound() {
        val silent = AudioEnvelope(startUs = 0L, durationUs = DURATION_US, hopUs = HOP_US, values = FloatArray(FRAMES))
        val random = Random(SEED)
        val sound = AudioEnvelope(
            startUs = 0L,
            durationUs = DURATION_US,
            hopUs = HOP_US,
            values = FloatArray(FRAMES) { random.nextFloat() },
        )

        assertEquals(SyncResult.Refused(SyncRefusal.Silent), estimateSync(sound, silent, maxLagUs = 10_000_000L))
    }

    private companion object {
        const val SEED = 7
    }
}
