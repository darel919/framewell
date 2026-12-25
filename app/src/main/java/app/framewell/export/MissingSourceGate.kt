package app.framewell.export

import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.selects.select

internal class MissingSourceGate(private val unreachable: (List<String>) -> Flow<Set<String>>) {
    suspend fun awaitReturn(missing: List<PendingSource>) {
        unreachable(missing.map(PendingSource::uri)).first { offline -> sourcesReturned(missing, offline) }
    }

    suspend fun runUnlessLost(sources: List<PendingSource>, work: suspend () -> Unit): List<PendingSource>? = coroutineScope {
        val lost = async { awaitLoss(sources) }
        val working = async { work() }
        try {
            select<List<PendingSource>?> {
                working.onAwait { null }
                lost.onAwait { it }
            }
        } finally {
            lost.cancel()
            working.cancel()
        }
    }

    private suspend fun awaitLoss(sources: List<PendingSource>): List<PendingSource> =
        unreachable(sources.map(PendingSource::uri))
            .map { offline -> sources.filter { source -> source.uri in offline } }
            .first { lost -> lost.isNotEmpty() }
}

internal fun sourcesReturned(waiting: List<PendingSource>, offline: Set<String>): Boolean =
    waiting.none { source -> source.uri in offline }
