package app.framewell.render.audio

import app.framewell.model.Track
import app.framewell.render.timeline.ClipSegment
import kotlin.math.min
import kotlin.math.pow

private const val MICROS_PER_SECOND = 1_000_000L
private const val DB_POWER_BASE = 10.0
private const val DB_SCALE = 20.0

internal class AudioShaping(
    private val gain: Float,
    private val leftGain: Float,
    private val rightGain: Float,
    private val fadeInUs: Long,
    private val fadeOutUs: Long,
    private val clipOffsetUs: Long,
    private val clipDurationUs: Long,
) {
    fun apply(samples: FloatArray, frameCount: Int, firstFrame: Long, sampleRate: Int) {
        for (frame in 0 until frameCount) {
            val timeUs = clipOffsetUs + (firstFrame + frame) * MICROS_PER_SECOND / sampleRate
            val envelope = gain * fadeAt(timeUs)
            samples[frame * 2] *= envelope * leftGain
            samples[frame * 2 + 1] *= envelope * rightGain
        }
    }

    private fun fadeAt(timeUs: Long): Float {
        val fadeIn = if (fadeInUs <= 0) 1f else (timeUs.toFloat() / fadeInUs).coerceIn(0f, 1f)
        val remainingUs = clipDurationUs - timeUs
        val fadeOut = if (fadeOutUs <= 0) 1f else (remainingUs.toFloat() / fadeOutUs).coerceIn(0f, 1f)
        return fadeIn * fadeOut
    }

    companion object {
        fun of(track: Track, segment: ClipSegment): AudioShaping {
            val clip = segment.clip
            val pan = (clip.pan + track.pan).coerceIn(-1f, 1f)
            return AudioShaping(
                gain = decibelsToLinear(clip.gainDb + track.gainDb),
                leftGain = min(1f, 1f - pan),
                rightGain = min(1f, 1f + pan),
                fadeInUs = clip.fadeInUs,
                fadeOutUs = clip.fadeOutUs,
                clipOffsetUs = segment.startUs - clip.startUs,
                clipDurationUs = clip.durationUs,
            )
        }

        private fun decibelsToLinear(decibels: Float): Float =
            DB_POWER_BASE.pow(decibels / DB_SCALE).toFloat()
    }
}
