package app.framewell.ui.grade

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.filterNot
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.flow.sample

private const val PLAYBACK_UPDATE_MILLIS = 200L

@Composable
internal fun rememberScopeSnapshot(request: ScopeRequest, analysis: ScopeAnalysis): State<ScopeSnapshot> {
    val snapshot = remember { mutableStateOf(ScopeSnapshot(request = null, outcome = ScopeOutcome.Pending)) }
    val latest by rememberUpdatedState(request)
    LaunchedEffect(analysis) {
        try {
            scopeRequests { latest }.collectLatest { target ->
                val outcome = analysis.outcomeFor(target)
                if (isCurrent(analysis, latest, target, outcome)) {
                    snapshot.value = ScopeSnapshot(target, outcome)
                }
            }
        } finally {
            analysis.close()
        }
    }
    return snapshot
}

private fun scopeRequests(latest: () -> ScopeRequest): Flow<ScopeRequest> {
    val changes = snapshotFlow { latest() }.distinctUntilChanged()
    val playback = changes
        .filter { it.playing }
        .sample(PLAYBACK_UPDATE_MILLIS)
        .filter { latest().playing }
    return merge(changes.filterNot { it.playing }, playback)
}

private suspend fun isCurrent(
    analysis: ScopeAnalysis,
    latest: ScopeRequest,
    target: ScopeRequest,
    outcome: ScopeOutcome,
): Boolean {
    val identity = outcome.identity() ?: return target == latest
    return analysis.isStillCurrent(latest, identity)
}

private fun ScopeOutcome.identity(): String? = when (this) {
    is ScopeOutcome.Ready -> route.identity
    is ScopeOutcome.Unavailable -> route.identity
    ScopeOutcome.Pending, ScopeOutcome.Failed -> null
}
