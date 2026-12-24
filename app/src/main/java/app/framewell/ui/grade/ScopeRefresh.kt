package app.framewell.ui.grade

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.conflate

private const val MIN_REFRESH_INTERVAL_MS = 200L

@Composable
internal fun rememberScopeOutcome(request: ScopeRequest, analysis: ScopeAnalysis): State<ScopeOutcome> {
    val outcome = remember { mutableStateOf<ScopeOutcome>(ScopeOutcome.Pending) }
    val latest by rememberUpdatedState(request)
    LaunchedEffect(analysis) {
        try {
            snapshotFlow { latest }.conflate().collect { target ->
                outcome.value = analysis.outcomeFor(target)
                delay(MIN_REFRESH_INTERVAL_MS)
            }
        } finally {
            analysis.close()
        }
    }
    return outcome
}
