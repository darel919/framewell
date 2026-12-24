package app.framewell.device.benchmark

import android.content.Context
import android.media.AudioManager

internal class AudioLatencyProbe(context: Context) {
    private val audio = context.getSystemService(AudioManager::class.java)

    fun measure(): Long {
        val sampleRate = audio.intProperty(AudioManager.PROPERTY_OUTPUT_SAMPLE_RATE) ?: DEFAULT_SAMPLE_RATE
        val periodFrames = audio.intProperty(AudioManager.PROPERTY_OUTPUT_FRAMES_PER_BUFFER) ?: DEFAULT_PERIOD_FRAMES
        val periodUs = periodFrames.toLong() * MICROS_PER_SECOND / sampleRate
        val outputUs = unavailableAsNull { AudioTimingProbe(sampleRate, periodFrames).outputLatencyUs() }
            ?: 2 * periodUs
        return outputUs + periodUs
    }

    private fun AudioManager.intProperty(name: String): Int? = getProperty(name)?.toIntOrNull()

    private companion object {
        const val DEFAULT_SAMPLE_RATE = 48_000
        const val DEFAULT_PERIOD_FRAMES = 480
        const val MICROS_PER_SECOND = 1_000_000L
    }
}
