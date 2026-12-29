package app.framewell.ui.grade

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Project
import app.framewell.render.scopes.ScopeSignal
import app.framewell.ui.controls.ChoiceChips

@Composable
internal fun ScopesSection(
    project: Project,
    clipId: String,
    playheadUs: Long,
    playing: Boolean,
    proxyRevision: String,
    previewDegraded: Boolean,
    renderSettings: app.framewell.ui.viewer.ScopeRenderSettings?,
) {
    val context = LocalContext.current
    val analysis = remember(context) { ScopeAnalysis(context.applicationContext) }
    var tap by rememberSaveable { mutableStateOf(ScopeTap.Program) }
    var simulated by rememberSaveable { mutableStateOf(false) }
    var view by rememberSaveable { mutableStateOf(WaveformView.Code) }
    val request = ScopeRequest(
        project = project,
        tap = if (simulated) ScopeTap.Simulation else tap,
        clipId = clipId,
        timeUs = playheadUs,
        playing = playing,
        proxyRevision = proxyRevision,
        previewDegraded = previewDegraded,
        renderSettings = renderSettings,
    )
    val snapshot by rememberScopeSnapshot(request, analysis)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ChoiceChips(
            options = ScopeTap.entries - ScopeTap.Simulation,
            selected = if (simulated) null else tap,
            labelOf = { stringResource(it.labelRes) },
            onSelect = {
                tap = it
                simulated = false
            },
        )
        SimulationSwitch(checked = simulated, change = { simulated = it })
        Text(stringResource(request.tap.noteRes), style = MaterialTheme.typography.bodySmall)
        ScopeBody(
            snapshot = snapshot,
            request = request,
            view = view,
            onViewSelect = { view = it },
            onShowSource = {
                tap = ScopeTap.Source
                simulated = false
            },
        )
    }
}

@Composable
private fun SimulationSwitch(checked: Boolean, change: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 48.dp)
            .toggleable(value = checked, role = Role.Switch, onValueChange = change),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Switch(checked = checked, onCheckedChange = null)
        Text(stringResource(ScopeTap.Simulation.labelRes), Modifier.padding(start = 12.dp))
    }
}

@Composable
private fun ScopeBody(
    snapshot: ScopeSnapshot,
    request: ScopeRequest,
    view: WaveformView,
    onViewSelect: (WaveformView) -> Unit,
    onShowSource: () -> Unit,
) {
    if (snapshot.request != request) {
        StaleBody(snapshot.outcome, view, onViewSelect)
        return
    }
    when (val outcome = snapshot.outcome) {
        ScopeOutcome.Pending -> Text(stringResource(R.string.grade_scope_updating_pending), style = MaterialTheme.typography.bodySmall)
        ScopeOutcome.Failed -> ScopeFailure(request.tap, R.string.grade_scope_failed, onShowSource)
        is ScopeOutcome.Unavailable -> ScopeFailure(
            request.tap,
            reasonRes(outcome.route.reason),
            onShowSource,
        )
        is ScopeOutcome.Ready -> ReadyBody(outcome, view, onViewSelect)
    }
}

@Composable
private fun ScopeFailure(tap: ScopeTap, @StringRes reason: Int, onShowSource: () -> Unit) {
    Text(stringResource(reason), style = MaterialTheme.typography.bodySmall)
    if (tap != ScopeTap.Source) {
        TextButton(onClick = onShowSource, modifier = Modifier.heightIn(min = 48.dp)) {
            Text(stringResource(R.string.grade_scope_show_source))
        }
    }
}

@Composable
private fun StaleBody(outcome: ScopeOutcome, view: WaveformView, onViewSelect: (WaveformView) -> Unit) {
    val ready = outcome as? ScopeOutcome.Ready
    val frameIndex = ready?.route?.evidence?.frameIndex
    if (ready == null || frameIndex == null) {
        Text(stringResource(R.string.grade_scope_updating_pending), style = MaterialTheme.typography.bodySmall)
        return
    }
    Text(stringResource(R.string.grade_scope_updating, frameIndex), style = MaterialTheme.typography.bodySmall)
    ReadyBody(ready, view, onViewSelect)
}

@Composable
private fun ReadyBody(ready: ScopeOutcome.Ready, view: WaveformView, onViewSelect: (WaveformView) -> Unit) {
    val scopes = ready.scopes
    Text(scopeLabel(ready.route), style = MaterialTheme.typography.bodySmall)
    if (ready.route.approximate) {
        Text(stringResource(R.string.grade_scope_approximate), style = MaterialTheme.typography.bodySmall)
    }
    ready.route.warnings.mapNotNull { warningRes(it) }.forEach {
        Text(stringResource(it), style = MaterialTheme.typography.bodySmall)
    }
    if (scopes.signal != ScopeSignal.SDR) {
        ChoiceChips(
            options = WaveformView.entries,
            selected = view,
            labelOf = { stringResource(viewLabelRes(scopes.signal, it == WaveformView.Luminance)) },
            onSelect = onViewSelect,
        )
    }
    ScopeGraphs(scopes, ready.images, ready.route, view)
}
