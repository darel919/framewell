package app.framewell.media.source

import android.content.Context
import android.net.Uri
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeoutOrNull
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors

internal object SourceReachability {
    private const val TIMEOUT_MS = 2_000L

    private val probes = Executors.newCachedThreadPool { task ->
        Thread(task, "framewell-source-probe").apply { isDaemon = true }
    }
    private val inFlight = ConcurrentHashMap<String, CompletableDeferred<Boolean>>()

    suspend fun isOnline(context: Context, uri: Uri): Boolean =
        withTimeoutOrNull(TIMEOUT_MS) { probe(context, uri).await() } ?: false

    private fun probe(context: Context, uri: Uri): CompletableDeferred<Boolean> {
        val key = uri.toString()
        val created = CompletableDeferred<Boolean>()
        inFlight.putIfAbsent(key, created)?.let { return it }
        probes.execute {
            val online = canRead(context, uri)
            inFlight.remove(key)
            created.complete(online)
        }
        return created
    }

    private fun canRead(context: Context, uri: Uri): Boolean = runCatching {
        context.contentResolver.openInputStream(uri)?.use { it.read() >= 0 } ?: false
    }.getOrDefault(false)
}
