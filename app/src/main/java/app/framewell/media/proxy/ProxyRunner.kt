package app.framewell.media.proxy

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.withContext
import java.io.File

internal class ProxyRunner(
    private val queue: ProxyQueue,
    private val layout: ProxyLayout,
    private val encoder: JobEncoder,
    private val notifier: ProxyNotifier,
    private val cacheLimit: ProxyCacheLimit,
    private val completions: MutableSharedFlow<Pair<String, String>>,
) {
    private val verifier = ProxyVerifier(layout)

    suspend fun drain() {
        while (true) {
            val job = queue.head() ?: return
            if (!runJob(job)) return
        }
    }

    private suspend fun runJob(job: ProxyJob): Boolean {
        try {
            withContext(Dispatchers.IO) { layout.commitFor(job.mediaId).recover() }
            val segments = encoder.encodeSegments(job)
            val candidate = layout.candidateFile(job.mediaId)
            val manifest = withContext(Dispatchers.IO) {
                concatSegments(segments, candidate)
                verifier.prepare(job, candidate, segments)
            }
            val published = queue.publishIfCurrent(job) {
                verifier.publish(job.mediaId, candidate, manifest)
            }
            if (published) {
                finish(job.mediaId, layout.outputFile(job.mediaId))
            } else {
                cacheLimit.enforce()
            }
            return true
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return fail(job, error)
        }
    }

    private suspend fun finish(mediaId: String, output: File) {
        withContext(Dispatchers.IO) { layout.clear(mediaId) }
        completions.emit(mediaId to output.path)
        cacheLimit.enforce()
    }

    private suspend fun fail(job: ProxyJob, error: Exception): Boolean {
        val attempts = job.attempts + 1
        if (attempts < MAX_ATTEMPTS) {
            if (queue.replaceIfCurrent(job, job.copy(attempts = attempts))) {
                delay(RETRY_DELAY_MS * attempts)
            }
            return true
        }
        try {
            withContext(Dispatchers.IO) { layout.commitFor(job.mediaId).recover() }
        } catch (recovery: CancellationException) {
            throw recovery
        } catch (recovery: Exception) {
            notifier.failed(job.name, "Proxy recovery failed: ${recovery.message}")
            return false
        }
        if (!queue.removeIfCurrent(job)) return true
        withContext(Dispatchers.IO) { layout.clear(job.mediaId) }
        notifier.failed(job.name, error.message)
        return true
    }

    private companion object {
        const val MAX_ATTEMPTS = 3
        const val RETRY_DELAY_MS = 2_000L
    }
}
