package app.framewell.media

import android.content.Context
import android.net.Uri
import app.framewell.media.decode.PeakAccumulator
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder

class WaveformCache(private val context: Context) {
    suspend fun peaks(media: Media): FloatArray = withContext(Dispatchers.IO) {
        require(media.id.isNotBlank()) { "Media needs a core-assigned id before it can have waveforms" }
        val file = File(File(context.cacheDir, "waveforms"), "${media.id}-${media.edgeHash}.peaks")
        readPeaks(file) ?: computePeaks(media).also { peaks ->
            file.writeAtomically { temp -> temp.writeBytes(encode(peaks)) }
        }
    }

    private fun computePeaks(media: Media): FloatArray {
        val accumulator = PeakAccumulator(FRAMES_PER_PEAK)
        PcmDecoder.decode(context, Uri.parse(media.uri), WAVEFORM_RATE_HZ) { stereo -> accumulator.push(stereo) }
        return accumulator.finish()
    }

    private fun readPeaks(file: File): FloatArray? {
        if (!file.isFile) return null
        val floats = ByteBuffer.wrap(file.readBytes()).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer()
        return FloatArray(floats.remaining()).also { floats.get(it) }
    }

    private fun encode(peaks: FloatArray): ByteArray {
        val buffer = ByteBuffer.allocate(peaks.size * Float.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
        buffer.asFloatBuffer().put(peaks)
        return buffer.array()
    }

    private companion object {
        const val WAVEFORM_RATE_HZ = 48_000
        const val PEAKS_PER_SECOND = 50
        const val FRAMES_PER_PEAK = WAVEFORM_RATE_HZ / PEAKS_PER_SECOND
    }
}
