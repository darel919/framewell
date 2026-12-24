package app.framewell.media.decode

import app.framewell.engine.NativeCore

internal class PeakAccumulator(private val framesPerPeak: Int) {
    private val chunks = ArrayList<FloatArray>()
    private var carry = FloatArray(0)

    fun push(stereo: FloatArray) {
        val combined = carry + downmix(stereo)
        val usable = combined.size - combined.size % framesPerPeak
        if (usable > 0) chunks += NativeCore.waveformPeaks(combined.copyOf(usable), framesPerPeak)
        carry = combined.copyOfRange(usable, combined.size)
    }

    fun finish(): FloatArray {
        if (carry.isNotEmpty()) chunks += NativeCore.waveformPeaks(carry, framesPerPeak)
        carry = FloatArray(0)
        val peaks = FloatArray(chunks.sumOf { it.size })
        var offset = 0
        for (chunk in chunks) {
            chunk.copyInto(peaks, offset)
            offset += chunk.size
        }
        return peaks
    }

    private fun downmix(stereo: FloatArray): FloatArray =
        FloatArray(stereo.size / 2) { (stereo[it * 2] + stereo[it * 2 + 1]) * 0.5f }
}
