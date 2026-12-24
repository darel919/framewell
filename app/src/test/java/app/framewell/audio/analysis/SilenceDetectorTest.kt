package app.framewell.audio.analysis

import org.junit.Assert.assertEquals
import org.junit.Test

private const val HOP_US = 20_000L

class SilenceDetectorTest {
    @Test
    fun silenceRangesKeepPaddingOnSoundSidesAndSkipShortGaps() {
        val frames = FloatArray(300) { index ->
            when (index) {
                in 0 until 50 -> 0f
                in 100 until 115 -> 0f
                in 150 until 250 -> 0f
                else -> SOUND
            }
        }
        val envelope = AudioEnvelope(startUs = 0L, durationUs = 6_000_000L, hopUs = HOP_US, values = frames)
        val settings = SilenceSettings(thresholdDb = -40f, minSilenceUs = 500_000L, paddingUs = 100_000L)

        assertEquals(
            listOf(TimeRange(0L, 900_000L), TimeRange(3_100_000L, 4_900_000L)),
            detectSilences(envelope, settings),
        )
    }

    private companion object {
        const val SOUND = 0.5f
    }
}
