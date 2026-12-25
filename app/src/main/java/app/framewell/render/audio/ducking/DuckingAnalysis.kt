package app.framewell.render.audio.ducking

import android.content.Context
import android.net.Uri
import app.framewell.media.PcmDecoder
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executor
import java.util.concurrent.Executors

internal object DuckingAnalysis {
    private const val THREAD_NAME = "ducking-analysis"

    val executor: Executor = Executors.newSingleThreadExecutor { task ->
        Thread(task, THREAD_NAME).apply { isDaemon = true }
    }

    private val envelopes = ConcurrentHashMap<EnvelopeKey, CompletableFuture<FloatArray>>()

    fun envelope(context: Context, uri: String, identity: String): CompletableFuture<FloatArray> {
        val key = EnvelopeKey(uri, identity)
        val future = envelopes.computeIfAbsent(key) {
            CompletableFuture.supplyAsync({ decode(context, uri) }, executor)
        }
        future.whenComplete { _, error -> if (error != null) envelopes.remove(key, future) }
        return future
    }

    private fun decode(context: Context, uri: String): FloatArray {
        val accumulator = EnvelopeAccumulator()
        PcmDecoder.decode(context, Uri.parse(uri), DuckingWindow.current.rateHz) { stereo -> accumulator.push(stereo) }
        return accumulator.finish()
    }

    private data class EnvelopeKey(val uri: String, val identity: String)
}
