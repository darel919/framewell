package app.framewell.export

import androidx.media3.transformer.Composition
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import androidx.media3.transformer.TransformationRequest
import java.io.File
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.add
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

private const val PROGRESS_INTERVAL_MS = 250L
private const val PERCENT = 100f

internal suspend fun Transformer.runExport(composition: Composition, output: File, onProgress: (Float) -> Unit): JsonObject =
    coroutineScope {
        val poller = launch { pollProgress(onProgress) }
        try {
            awaitExport(composition, output.path)
        } finally {
            poller.cancel()
        }
    }

private suspend fun Transformer.pollProgress(onProgress: (Float) -> Unit) {
    val holder = ProgressHolder()
    while (true) {
        if (getProgress(holder) == Transformer.PROGRESS_STATE_AVAILABLE) {
            onProgress(holder.progress / PERCENT)
        }
        delay(PROGRESS_INTERVAL_MS)
    }
}

private suspend fun Transformer.awaitExport(composition: Composition, path: String): JsonObject =
    suspendCancellableCoroutine { continuation ->
        val fallbacks = mutableListOf<JsonObject>()
        val listener = object : Transformer.Listener {
            override fun onFallbackApplied(
                composition: Composition,
                originalTransformationRequest: TransformationRequest,
                fallbackTransformationRequest: TransformationRequest,
            ) {
                fallbacks.add(buildJsonObject {
                    put("original", originalTransformationRequest.evidence())
                    put("effective", fallbackTransformationRequest.evidence())
                })
            }

            override fun onCompleted(composition: Composition, result: ExportResult) {
                removeListener(this)
                continuation.resume(buildJsonObject {
                    put("videoEncoder", result.videoEncoderName)
                    put("videoMime", result.videoMimeType)
                    put("averageVideoBitrate", result.averageVideoBitrate)
                    put("width", result.width)
                    put("height", result.height)
                    put("requestedHdrMode", composition.hdrMode)
                    putJsonArray("fallbacks") { fallbacks.forEach { add(it) } }
                })
            }

            override fun onError(composition: Composition, result: ExportResult, exception: ExportException) {
                removeListener(this)
                continuation.resumeWithException(exception)
            }
        }
        addListener(listener)
        continuation.invokeOnCancellation {
            removeListener(listener)
            this@awaitExport.cancel()
        }
        start(composition, path)
    }

private fun TransformationRequest.evidence(): JsonObject = buildJsonObject {
    put("videoMime", videoMimeType)
    put("audioMime", audioMimeType)
    put("height", outputHeight)
    put("hdrMode", hdrMode)
}
