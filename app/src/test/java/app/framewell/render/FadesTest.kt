package app.framewell.render

import app.framewell.model.Clip
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import org.junit.Assert.assertTrue
import org.junit.Test

class FadesTest {
    @Test
    fun unifiedFadeGainMatchesLegacyFormulaOverDenseGrid() {
        val mismatches = gridClips().flatMap { clip ->
            samplesFor(clip).mapNotNull { time ->
                val expected = legacyFadeGain(time, clip.durationUs, clip.fadeInUs, clip.fadeOutUs)
                val actual = clip.fadeGainAt(time)
                if (expected == actual) null else describe(clip, time, expected, actual)
            }
        }
        assertTrue("fade gain diverged in ${mismatches.size} samples: ${mismatches.take(5)}", mismatches.isEmpty())
    }

    private fun describe(clip: Clip, timeUs: Long, expected: Float, actual: Float): String =
        "duration=${clip.durationUs} fadeIn=${clip.fadeInUs} fadeOut=${clip.fadeOutUs} " +
            "transitionIn=${clip.transitionIn} t=$timeUs expected=$expected actual=$actual"

    private fun gridClips(): List<Clip> = DURATIONS.flatMap { duration ->
        FADES.flatMap { fadeIn ->
            FADES.flatMap { fadeOut ->
                TRANSITIONS_IN.map { transitionIn ->
                    Clip(durationUs = duration, fadeInUs = fadeIn, fadeOutUs = fadeOut, transitionIn = transitionIn)
                }
            }
        }
    }

    private fun samplesFor(clip: Clip): List<Long> {
        val duration = clip.durationUs
        val boundaries = listOf(clip.fadeInUs, duration - clip.fadeOutUs).flatMap { listOf(it - 1, it, it + 1) }
        val evenlySpaced = (0..SAMPLE_STEPS).map { duration * it / SAMPLE_STEPS }
        return evenlySpaced + (-2L..2L) + (duration - 2..duration + 2) + boundaries
    }

    private fun legacyFadeGain(timeUs: Long, durationUs: Long, fadeInUs: Long, fadeOutUs: Long): Float {
        val fadeIn = if (fadeInUs <= 0) 1f else (timeUs.toFloat() / fadeInUs).coerceIn(0f, 1f)
        val fadeOut = if (fadeOutUs <= 0) 1f else ((durationUs - timeUs).toFloat() / fadeOutUs).coerceIn(0f, 1f)
        return fadeIn * fadeOut
    }

    private companion object {
        const val SAMPLE_STEPS = 256L
        val DURATIONS = listOf(0L, 1L, 2L, 3L, 7L, 500_000L, 4_000_000L)
        val FADES = listOf(-1_000_000L, -1L, 0L, 1L, 2L, 3L, 250_000L, 500_000L, 2_000_000L, 4_000_000L)
        val TRANSITIONS_IN: List<Transition?> = listOf(
            null,
            Transition(TransitionKind.fadeFromBlack, 1_000_000),
            Transition(TransitionKind.crossDissolve, 500_000),
            Transition(TransitionKind.wipe, 0),
        )
    }
}
