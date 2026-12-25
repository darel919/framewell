package app.framewell.render.audio.ducking

import app.framewell.engine.NativeCore

internal class EnvelopeAccumulator(private val window: DuckingWindow = DuckingWindow.current) {
    private val chunks = ArrayList<FloatArray>()
    private var carry = FloatArray(0)

    fun push(stereo: FloatArray) {
        val combined = carry + downmix(stereo)
        val usable = combined.size - combined.size % window.frames
        if (usable > 0) chunks += analyze(combined.copyOf(usable))
        carry = combined.copyOfRange(usable, combined.size)
    }

    fun finish(): FloatArray {
        if (carry.isNotEmpty()) chunks += analyze(carry)
        carry = FloatArray(0)
        val decibels = FloatArray(chunks.sumOf { it.size })
        var offset = 0
        for (chunk in chunks) {
            chunk.copyInto(decibels, offset)
            offset += chunk.size
        }
        chunks.clear()
        return decibels
    }

    private fun analyze(mono: FloatArray): FloatArray = NativeCore.envelopeDb(mono, window.rateHz, window.windowMs)

    private fun downmix(stereo: FloatArray): FloatArray =
        FloatArray(stereo.size / 2) { (stereo[it * 2] + stereo[it * 2 + 1]) * 0.5f }
}
