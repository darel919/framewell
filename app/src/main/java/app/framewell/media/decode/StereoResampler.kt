package app.framewell.media.decode

import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.min

internal class StereoResampler(private val sourceRate: Int, private val targetRate: Int) {
    private val step = sourceRate.toDouble() / targetRate
    private var buffered = FloatArray(0)
    private var frames = 0
    private var cursor = 0.0

    fun process(stereo: FloatArray): FloatArray {
        if (sourceRate == targetRate) return stereo
        append(stereo)
        val produced = ceil((frames - 1 - cursor) / step).toInt().coerceAtLeast(0)
        val output = FloatArray(produced * 2)
        for (frame in 0 until produced) {
            interpolate(output, frame)
            cursor += step
        }
        discardConsumed()
        return output
    }

    private fun append(stereo: FloatArray) {
        val needed = frames * 2 + stereo.size
        if (buffered.size < needed) buffered = buffered.copyOf(max(needed, buffered.size * 2))
        stereo.copyInto(buffered, frames * 2)
        frames += stereo.size / 2
    }

    private fun interpolate(output: FloatArray, frame: Int) {
        val index = cursor.toInt()
        val fraction = (cursor - index).toFloat()
        for (channel in 0..1) {
            val left = buffered[index * 2 + channel]
            val right = buffered[index * 2 + 2 + channel]
            output[frame * 2 + channel] = left + (right - left) * fraction
        }
    }

    private fun discardConsumed() {
        val consumed = min(cursor.toInt(), frames)
        if (consumed == 0) return
        buffered.copyInto(buffered, 0, consumed * 2, frames * 2)
        frames -= consumed
        cursor -= consumed
    }
}
