package app.framewell.audio.downmix

import kotlin.math.abs
import kotlin.math.max

private const val STEREO = 2
private const val FIVE_POINT_ONE = 6
private const val SEVEN_POINT_ONE = 8
private const val MINUS_3_DB = 0.70710677f

private const val FRONT_LEFT = 0
private const val FRONT_RIGHT = 1
private const val CENTRE = 2
private const val BACK_LEFT = 4
private const val BACK_RIGHT = 5
private const val SIDE_LEFT = 6
private const val SIDE_RIGHT = 7

internal class StereoDownmix private constructor(
    private val channels: Int,
    private val left: FloatArray,
    private val right: FloatArray,
) {
    fun toStereo(samples: FloatArray): FloatArray {
        if (channels == STEREO) return samples
        val frames = samples.size / channels
        val stereo = FloatArray(frames * STEREO)
        mixInto(samples, frames, stereo)
        return stereo
    }

    fun mixInto(samples: FloatArray, frames: Int, stereo: FloatArray) {
        for (frame in 0 until frames) mixFrame(samples, frame, stereo)
    }

    private fun mixFrame(samples: FloatArray, frame: Int, stereo: FloatArray) {
        val first = frame * channels
        var mixedLeft = 0f
        var mixedRight = 0f
        for (channel in 0 until channels) {
            val sample = samples[first + channel]
            mixedLeft += sample * left[channel]
            mixedRight += sample * right[channel]
        }
        stereo[frame * STEREO] = mixedLeft
        stereo[frame * STEREO + 1] = mixedRight
    }

    companion object {
        fun forChannels(channels: Int): StereoDownmix {
            require(channels >= 1) { "A stream needs at least one channel, got $channels" }
            return when (channels) {
                1 -> build(1, left = mapOf(FRONT_LEFT to 1f), right = mapOf(FRONT_LEFT to 1f))
                STEREO -> build(STEREO, left = mapOf(FRONT_LEFT to 1f), right = mapOf(FRONT_RIGHT to 1f))
                FIVE_POINT_ONE -> fivePointOne()
                SEVEN_POINT_ONE -> sevenPointOne()
                else -> parityFallback(channels)
            }
        }

        private fun fivePointOne(): StereoDownmix = build(
            FIVE_POINT_ONE,
            left = mapOf(FRONT_LEFT to 1f, CENTRE to MINUS_3_DB, BACK_LEFT to MINUS_3_DB),
            right = mapOf(FRONT_RIGHT to 1f, CENTRE to MINUS_3_DB, BACK_RIGHT to MINUS_3_DB),
        )

        private fun sevenPointOne(): StereoDownmix = build(
            SEVEN_POINT_ONE,
            left = mapOf(
                FRONT_LEFT to 1f,
                CENTRE to MINUS_3_DB,
                BACK_LEFT to MINUS_3_DB,
                SIDE_LEFT to MINUS_3_DB * MINUS_3_DB,
            ),
            right = mapOf(
                FRONT_RIGHT to 1f,
                CENTRE to MINUS_3_DB,
                BACK_RIGHT to MINUS_3_DB,
                SIDE_RIGHT to MINUS_3_DB * MINUS_3_DB,
            ),
        )

        private fun parityFallback(channels: Int): StereoDownmix {
            val leftSlots = (0 until channels step 2).toList()
            val rightSlots = (1 until channels step 2).toList()
            return build(
                channels,
                left = leftSlots.associateWith { 1f / leftSlots.size },
                right = rightSlots.associateWith { 1f / rightSlots.size },
            )
        }

        private fun build(channels: Int, left: Map<Int, Float>, right: Map<Int, Float>): StereoDownmix {
            val scale = 1f / max(1f, max(absoluteSum(left), absoluteSum(right)))
            return StereoDownmix(channels, weights(channels, left, scale), weights(channels, right, scale))
        }

        private fun absoluteSum(weights: Map<Int, Float>): Float =
            weights.values.fold(0f) { sum, weight -> sum + abs(weight) }

        private fun weights(channels: Int, entries: Map<Int, Float>, scale: Float): FloatArray =
            FloatArray(channels) { (entries[it] ?: 0f) * scale }
    }
}
