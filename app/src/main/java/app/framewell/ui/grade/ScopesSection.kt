package app.framewell.ui.grade

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.render.scopes.ScopeSignal
import app.framewell.render.visual.GradeScopePass
import app.framewell.ui.controls.ChoiceChips

@Composable
fun ScopesSection(clip: Clip, media: Media?, sourceUs: Long, playing: Boolean) {
    val context = LocalContext.current
    val analysis = remember(context) { ScopeAnalysis(context.applicationContext, GradeScopePass()) }
    var origin by rememberSaveable { mutableStateOf(ScopeOrigin.Graded) }
    val request = ScopeRequest(
        media = media,
        sourceUs = sourceUs,
        playing = playing,
        look = if (origin == ScopeOrigin.Graded) GradeLook.of(clip) else null,
    )
    val outcome by rememberScopeOutcome(request, analysis)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ChoiceChips(
            options = ScopeOrigin.entries,
            selected = origin,
            labelOf = { stringResource(it.labelRes) },
            onSelect = { origin = it },
        )
        Text(stringResource(origin.noteRes), style = MaterialTheme.typography.bodySmall)
        ScopeBody(outcome = outcome, playing = playing)
    }
}

@Composable
private fun ScopeBody(outcome: ScopeOutcome, playing: Boolean) {
    when {
        playing -> Text(stringResource(R.string.grade_scopes_paused), style = MaterialTheme.typography.bodySmall)
        outcome is ScopeOutcome.Ready -> {
            val signal = when (outcome.frame.signal) {
                ScopeSignal.SDR -> stringResource(R.string.grade_scope_signal)
                ScopeSignal.HLG -> stringResource(R.string.grade_scope_hdr_signal, "HLG")
                ScopeSignal.PQ -> stringResource(R.string.grade_scope_hdr_signal, "PQ")
            }
            Text(signal, style = MaterialTheme.typography.bodySmall)
            ScopeGraphs(outcome.frame)
        }
        outcome == ScopeOutcome.NoFrame -> Text(stringResource(R.string.grade_scopes_unavailable), style = MaterialTheme.typography.bodySmall)
        outcome == ScopeOutcome.Failed -> Text(stringResource(R.string.grade_scope_failed), style = MaterialTheme.typography.bodySmall)
    }
}
