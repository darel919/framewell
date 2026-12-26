package app.framewell.media.source

import android.content.Context
import android.net.Uri
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeoutOrNull
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors

internal object SourceReachability {
    private const val TIMEOUT_MS = 3_000L

    private val probes = Executors.newCachedThreadPool { task ->
        Thread(task, "framewell-source-probe").apply { isDaemon = true }
    }
    private val inFlight = ConcurrentHashMap<String, CompletableDeferred<Boolean>>()

    suspend fun isOnline(context: Context, uri: Uri): Boolean =
        isReadable(uri.toString()) { canRead(context, uri) }

    suspend fun isReadable(key: String, read: () -> Boolean): Boolean =
        withTimeoutOrNull(TIMEOUT_MS) { probe(key, read).await() } ?: false

    private fun probe(key: String, read: () -> Boolean): CompletableDeferred<Boolean> {
        val created = CompletableDeferred<Boolean>()
        inFlight.putIfAbsent(key, created)?.let { return it }
        probes.execute {
            val online = runCatching(read).getOrDefault(false)
            inFlight.remove(key)
            created.complete(online)
        }
        return created
    }

    private fun canRead(context: Context, uri: Uri): Boolean = runCatching {
        context.contentResolver.openInputStream(uri)?.use { stream -> stream.read() } != null
    }.getOrDefault(false)
}
