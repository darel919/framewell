package app.framewell.ui.viewer

import android.content.Context
import android.net.Uri
import app.framewell.media.PcmDecoder
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val MICROS_PER_SECOND = 1_000_000L
private const val INITIAL_CAPACITY = 1 shl 16

suspend fun decodeAudioWindow(
    context: Context,
    media: Media,
    startUs: Long,
    endUs: Long,
    sampleRate: Int,
    mono: Boolean,
): FloatArray = withContext(Dispatchers.IO) {
    val window = AudioWindow(
        startFrame = startUs * sampleRate / MICROS_PER_SECOND,
        endFrame = endUs * sampleRate / MICROS_PER_SECOND,
        mono = mono,
    )
    PcmDecoder.decode(context, Uri.parse(media.uri), sampleRate) { stereo -> window.accept(stereo) }
    window.finish()
}

private class AudioWindow(
    private val startFrame: Long,
    private val endFrame: Long,
    private val mono: Boolean,
) {
    private val channels = if (mono) 1 else 2
    private var buffer = FloatArray(INITIAL_CAPACITY * channels)
    private var size = 0
    private var framesSeen = 0L

    fun accept(stereo: FloatArray) {
        val frames = stereo.size / 2
        for (frame in 0 until frames) {
            val absolute = framesSeen + frame
            if (absolute < startFrame || absolute >= endFrame) continue
            val left = stereo[frame * 2]
            val right = stereo[frame * 2 + 1]
            if (mono) append((left + right) * 0.5f) else {
                append(left)
                append(right)
            }
        }
        framesSeen += frames
    }

    fun finish(): FloatArray = buffer.copyOf(size)

    private fun append(sample: Float) {
        if (size == buffer.size) buffer = buffer.copyOf(buffer.size * 2)
        buffer[size++] = sample
    }
}
