package app.framewell.media.proxy

import android.content.Context
import android.net.Uri
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.effect.Presentation
import androidx.media3.transformer.Composition
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.Effects
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import kotlinx.coroutines.CancellableContinuation
import kotlinx.coroutines.suspendCancellableCoroutine
import java.io.File
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

internal class ProxyTranscoder(private val context: Context, private val targetHeight: Int) {
    private var current: Transformer? = null

    suspend fun encode(source: Uri, segment: Segment, sourceHeight: Int, output: File): Unit =
        suspendCancellableCoroutine { continuation ->
            val transformer = newTransformer(continuation)
            current = transformer
            continuation.invokeOnCancellation { transformer.cancel() }
            transformer.start(editedItem(source, segment, sourceHeight), output.path)
        }

    fun progressPercent(): Int {
        val transformer = current ?: return 0
        val holder = ProgressHolder()
        return if (transformer.getProgress(holder) == Transformer.PROGRESS_STATE_AVAILABLE) holder.progress else 0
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

    private fun editedItem(source: Uri, segment: Segment, sourceHeight: Int): EditedMediaItem {
        val clip = MediaItem.ClippingConfiguration.Builder()
            .setStartPositionUs(segment.startUs)
            .setEndPositionUs(segment.endUs)
            .build()
        val item = MediaItem.Builder().setUri(source).setClippingConfiguration(clip).build()
        return EditedMediaItem.Builder(item).setEffects(effects(sourceHeight)).build()
    }

    private fun effects(sourceHeight: Int): Effects =
        if (sourceHeight > targetHeight) {
            Effects(emptyList(), listOf(Presentation.createForHeight(targetHeight)))
        } else {
            Effects.EMPTY
        }
}
