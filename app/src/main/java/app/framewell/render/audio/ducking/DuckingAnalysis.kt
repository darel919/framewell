package app.framewell.render.audio.ducking

import app.framewell.device.BackgroundWork
import android.content.Context
import android.net.Uri
import app.framewell.media.MediaJob
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executor
import java.util.concurrent.Executors
import kotlinx.coroutines.runBlocking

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

    private fun decode(context: Context, uri: String): FloatArray = runBlocking {
        val window = DuckingWindow.current
        BackgroundWork.checkpoint(context)
        MediaJob.decibels(context, Uri.parse(uri), window.rateHz, window.windowMs).use { job ->
            job.consumePaced(context)
            job.finish()
        }
    }

    private data class EnvelopeKey(val uri: String, val identity: String)
}
