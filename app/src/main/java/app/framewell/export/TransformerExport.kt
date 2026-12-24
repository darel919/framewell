package app.framewell.export

import androidx.media3.transformer.Composition
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import java.io.File
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine

private const val PROGRESS_INTERVAL_MS = 250L
private const val PERCENT = 100f

internal suspend fun Transformer.runExport(composition: Composition, output: File, onProgress: (Float) -> Unit) {
    coroutineScope {
        val poller = launch { pollProgress(onProgress) }
        try {
            awaitExport(composition, output.path)
        } finally {
            poller.cancel()
        }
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

private suspend fun Transformer.awaitExport(composition: Composition, path: String): Unit =
    suspendCancellableCoroutine<Unit> { continuation ->
        val listener = object : Transformer.Listener {
            override fun onCompleted(composition: Composition, result: ExportResult) {
                removeListener(this)
                continuation.resume(Unit)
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
