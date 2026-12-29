package app.framewell.media.proxy

import android.content.Context
import android.util.Log
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.effect.Presentation
import androidx.media3.transformer.Composition
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.EditedMediaItemSequence
import androidx.media3.transformer.Effects
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import app.framewell.FramewellApp
import app.framewell.diagnostics.LogLevel
import app.framewell.engine.askCore
import java.io.File
import java.io.IOException
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlinx.coroutines.CancellableContinuation
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal enum class Route(val wire: String) {
    Native("native"),
    Media3("media3");

    fun alternate(): Route = if (this == Native) Media3 else Native

    companion object {
        fun fromWire(value: String?): Route? = values().firstOrNull { it.wire == value }
    }
}

internal class ProxyTranscoder(private val context: Context, internal val targetHeight: Int) {
    private val nativeEncoder = NativeSegmentEncoder(context, targetHeight)
    private var current: Transformer? = null

    suspend fun encode(job: ProxyJob, segment: Segment, output: File, preferred: Route): Route =
        when (preferred) {
            Route.Native -> encodeNative(job, segment, output)
            Route.Media3 -> {
                checkMedia3Track(job)
                encodeWithMedia3(job, segment, output)
                Route.Media3
            }
        }

    fun progressPercent(): Int {
        val transformer = current ?: return nativeEncoder.progressPercent()
        val holder = ProgressHolder()
        return if (transformer.getProgress(holder) == Transformer.PROGRESS_STATE_AVAILABLE) holder.progress else 0
    }

    fun checkpointCodecConfiguration(): String = "media3-h264-sdr/1|${nativeEncoder.codecConfiguration()}"

    private suspend fun encodeNative(job: ProxyJob, segment: Segment, output: File): Route {
        val reply = nativeEncoder.encode(job, segment, output)
        return when (reply.status) {
            STATUS_DONE -> Route.Native
            STATUS_CANCELLED -> throw CancellationException("Proxy encoding was paused")
            else -> {
                val message = "Native proxy cannot finish ${job.mediaId}, using Media3: ${reply.reason}"
                Log.w(TAG, message)
                (context.applicationContext as FramewellApp).diagnostics.record(LogLevel.WARN, "proxy", message)
                withContext(Dispatchers.IO) {
                    if (output.exists() && !output.delete()) {
                        throw IOException("Cannot remove the incomplete native proxy segment")
                    }
                }
                checkMedia3Track(job)
                encodeWithMedia3(job, segment, output)
                Route.Media3
            }
        }
    }

    private suspend fun encodeWithMedia3(job: ProxyJob, segment: Segment, output: File) {
        try {
            suspendCancellableCoroutine<Unit> { continuation ->
                val transformer = newTransformer(continuation)
                current = transformer
                continuation.invokeOnCancellation { transformer.cancel() }
                transformer.start(composition(job, segment), output.path)
            }
        } finally {
            current = null
        }
    }

    private fun newTransformer(continuation: CancellableContinuation<Unit>): Transformer =
        Transformer.Builder(context)
            .setVideoMimeType(MimeTypes.VIDEO_H264)
            .addListener(object : Transformer.Listener {
                override fun onCompleted(composition: Composition, result: ExportResult) {
                    continuation.resume(Unit)
                }

                override fun onError(composition: Composition, result: ExportResult, exception: ExportException) {
                    continuation.resumeWithException(exception)
                }
            })
            .build()

    private fun composition(job: ProxyJob, segment: Segment): Composition {
        val sequence = EditedMediaItemSequence.Builder(listOf(editedItem(job, segment))).build()
        return Composition.Builder(listOf(sequence))
            .setHdrMode(Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL)
            .build()
    }

    private fun editedItem(job: ProxyJob, segment: Segment): EditedMediaItem {
        val clip = MediaItem.ClippingConfiguration.Builder()
            .setStartPositionUs(segment.startUs)
            .setEndPositionUs(segment.endUs)
            .build()
        val item = MediaItem.Builder().setUri(job.sourceUri).setClippingConfiguration(clip).build()
        return EditedMediaItem.Builder(item).setEffects(effects(job.sourceHeight)).build()
    }

    private fun effects(sourceHeight: Int): Effects =
        if (sourceHeight > targetHeight) {
            Effects(emptyList(), listOf(Presentation.createForHeight(targetHeight)))
        } else {
            Effects.EMPTY
        }

    private fun checkMedia3Track(job: ProxyJob) {
        val available = askCore("media", "proxyTrackAvailable") {
            put("selectedVideoTrackIndex", job.selectedVideoTrackIndex)
            put("firstVideoTrackIndex", job.firstVideoTrackIndex)
        }.jsonPrimitive.boolean
        if (!available) throw IOException("Media3 cannot select the selected source video track")
    }

    private companion object {
        const val TAG = "ProxyTranscoder"
        const val STATUS_DONE = "done"
        const val STATUS_CANCELLED = "cancelled"
    }
}
