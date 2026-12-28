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
            runJob(job)
        }
    }

    private suspend fun runJob(job: ProxyJob) {
        try {
            withContext(Dispatchers.IO) { layout.commitFor(job.mediaId).recover() }
            val segments = encoder.encodeSegments(job)
            val candidate = layout.candidateFile(job.mediaId)
            withContext(Dispatchers.IO) {
                concatSegments(segments, candidate)
                verifier.publish(job, candidate)
            }
            finish(job, layout.outputFile(job.mediaId))
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            fail(job, error)
        }
    }

    private suspend fun finish(job: ProxyJob, output: File) {
        if (!queue.removeIfCurrent(job)) {
            cacheLimit.enforce()
            return
        }
        withContext(Dispatchers.IO) { layout.clear(job.mediaId) }
        completions.emit(job.mediaId to output.path)
        cacheLimit.enforce()
    }

    private suspend fun fail(job: ProxyJob, error: Exception) {
        val attempts = job.attempts + 1
        if (attempts < MAX_ATTEMPTS) {
            if (queue.replaceIfCurrent(job, job.copy(attempts = attempts))) {
                delay(RETRY_DELAY_MS * attempts)
            }
            return
        }
        if (!queue.removeIfCurrent(job)) return
        withContext(Dispatchers.IO) { layout.clear(job.mediaId) }
        notifier.failed(job.name, error.message)
    }

    private companion object {
        const val MAX_ATTEMPTS = 3
        const val RETRY_DELAY_MS = 2_000L
    }
}
