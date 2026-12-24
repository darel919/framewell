package app.framewell.media

import android.content.Context
import android.net.Uri
import app.framewell.media.source.SourceReachability
import app.framewell.model.Media
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map

class SourceMonitor(private val context: Context) {
    fun watch(media: () -> List<Media>): Flow<Set<String>> = flow {
        while (true) {
            val sources = media()
            emit(Probe(sources.map(Media::uri), offlineIds(sources)))
            delay(PROBE_INTERVAL_MS)
        }
    }.distinctUntilChanged().map { it.unreachable }

    private suspend fun offlineIds(sources: List<Media>): Set<String> = coroutineScope {
        sources.map { source ->
            async { source.id.takeIf { !SourceReachability.isOnline(context, Uri.parse(source.uri)) } }
        }.awaitAll().filterNotNullTo(mutableSetOf())
    }

    private data class Probe(val uris: List<String>, val unreachable: Set<String>)

    private companion object {
        const val PROBE_INTERVAL_MS = 800L
    }
}
