package app.framewell.media

import android.content.Context
import androidx.core.net.toUri
import app.framewell.FramewellApp
import app.framewell.media.source.SourceReachability
import app.framewell.media.source.offlineSources
import app.framewell.model.Media
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged

class SourceMonitor(private val context: Context) {
    fun watch(media: () -> List<Media>): Flow<Set<String>> =
        foregroundProbes { media().associate { source -> source.id to source.uri } }

    fun watchUris(uris: List<String>): Flow<Set<String>> = probes { uris.associateWith { uri -> uri } }

    suspend fun offlineUris(uris: List<String>): Set<String> = offlineIds(uris.associateWith { uri -> uri })

    private fun foregroundProbes(sources: () -> Map<String, String>): Flow<Set<String>> = channelFlow {
        val foreground = (context.applicationContext as FramewellApp).foreground
        foreground.collectLatest { visible ->
            while (visible) {
                send(offlineIds(sources()))
                delay(PROBE_INTERVAL_MS)
            }
        }
    }.distinctUntilChanged()

    private fun probes(sources: () -> Map<String, String>): Flow<Set<String>> = channelFlow {
        while (true) {
            send(offlineIds(sources()))
            delay(PROBE_INTERVAL_MS)
        }
    }.distinctUntilChanged()

    private suspend fun offlineIds(sources: Map<String, String>): Set<String> = coroutineScope {
        val probes = sources.map { (key, uri) ->
            async { key to SourceReachability.isOnline(context, uri.toUri()) }
        }.awaitAll()
        offlineSources(probes)
    }

    private companion object {
        const val PROBE_INTERVAL_MS = 800L
    }
}
