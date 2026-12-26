package app.framewell.render.scopes

import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import app.framewell.media.MediaFile
import java.io.IOException

object ScopeAnalyzer {
    private const val BINS = 256
    private const val PLANE = BINS * BINS
    private const val CHANNELS = 3
    private const val WAVEFORM = BINS
    private const val VECTORSCOPE = WAVEFORM + PLANE
    private const val PARADE = VECTORSCOPE + PLANE
    private const val COUNT_LENGTH = PARADE + CHANNELS * PLANE

    private var argb = IntArray(0)
    private val counts = IntArray(COUNT_LENGTH)

    @Synchronized
    fun analyze(frame: Bitmap): Scopes {
        val width = frame.width
        val height = frame.height
        if (argb.size != width * height) argb = IntArray(width * height)
        frame.getPixels(argb, 0, width, 0, 0, width, height)
        ScopeNative.analyze(argb, width, height, counts)
        return snapshot(ScopeSignal.SDR)
    }

    @Synchronized
    internal fun analyzeHdrSource(context: Context, uri: Uri, timeUs: Long): Scopes? {
        val format = try {
            MediaFile.open(context, uri).use { file ->
                ScopeNative.analyzeHdrSource(file.fd, file.offset, file.length, timeUs, counts)
            }
        } catch (error: IOException) {
            return null
        } catch (error: SecurityException) {
            return null
        }
        val signal = when (format) {
            1 -> ScopeSignal.HLG
            2 -> ScopeSignal.PQ
            else -> return null
        }
        return snapshot(signal)
    }

    private fun snapshot(signal: ScopeSignal): Scopes = Scopes(
        signal = signal,
        histogram = counts.copyOfRange(0, BINS),
        waveform = plane(WAVEFORM),
        vectorscope = plane(VECTORSCOPE),
        parade = Array(CHANNELS) { channel -> plane(PARADE + channel * PLANE) },
    )

    private fun plane(start: Int): Array<IntArray> = Array(BINS) { row ->
        counts.copyOfRange(start + row * BINS, start + (row + 1) * BINS)
    }
}
