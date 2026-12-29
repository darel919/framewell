package app.framewell.ui.viewer

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.monitor.MonitorMode
import app.framewell.monitor.MonitorState
import app.framewell.monitor.ProgramMonitor
import java.text.NumberFormat
import kotlinx.coroutines.delay

@Composable
internal fun ProgramMonitorControl() {
    val controller = LocalProgramMonitor.current ?: return
    val state by controller.state.collectAsStateWithLifecycle()
    val current = state ?: return
    var open by remember { mutableStateOf(false) }
    TextButton(onClick = { open = true }, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(R.string.program_monitor_title))
    }
    if (open) ProgramMonitorDialog(controller, current) { open = false }
}

@Composable
private fun ProgramMonitorDialog(controller: ProgramMonitor, state: MonitorState, dismiss: () -> Unit) {
    LaunchedEffect(controller) {
        while (true) {
            controller.sampleGraphicsMemory()
            delay(GRAPHICS_SAMPLE_INTERVAL_MS)
        }
    }
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.program_monitor_title)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                MonitorReadout(controller, state)
                MonitorOnOff(state.off, controller::setOff)
                Column(Modifier.selectableGroup()) {
                    for (display in state.options) {
                        MonitorChoice(display.name, state.display?.id == display.id, !state.off) {
                            controller.select(display.id)
                        }
                    }
                }
                MonitorSwitch(R.string.program_monitor_blackout, state.blackout, !state.off, controller::blackout)
                MonitorSwitch(R.string.program_monitor_pattern, state.pattern, !state.off && !state.blackout, controller::pattern)
                MonitorViewing(state, controller::viewing)
                MonitorMatching(state, controller::matching)
                Text(stringResource(R.string.program_monitor_mirror_note), style = MaterialTheme.typography.bodySmall)
            }
        },
        confirmButton = { TextButton(onClick = dismiss, modifier = Modifier.heightIn(min = 48.dp)) {
            Text(stringResource(android.R.string.ok))
        } },
    )
}

@Composable
private fun MonitorOnOff(off: Boolean, onOff: (Boolean) -> Unit) {
    Row(Modifier.selectableGroup()) {
        MonitorChoice(stringResource(R.string.program_monitor_auto), !off) { onOff(false) }
        MonitorChoice(stringResource(R.string.program_monitor_off), off) { onOff(true) }
    }
}

@Composable
private fun MonitorChoice(label: String, selected: Boolean, enabled: Boolean = true, select: () -> Unit) {
    Row(
        Modifier.heightIn(min = 48.dp)
            .selectable(selected = selected, enabled = enabled, role = Role.RadioButton, onClick = select)
            .padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, enabled = enabled, onClick = null)
        Text(label, Modifier.padding(start = 8.dp))
    }
}

@Composable
private fun MonitorSwitch(@StringRes label: Int, checked: Boolean, enabled: Boolean, change: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 48.dp)
            .toggleable(value = checked, enabled = enabled, role = Role.Switch, onValueChange = change),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Switch(checked = checked, onCheckedChange = null, enabled = enabled)
        Text(stringResource(label), Modifier.padding(start = 12.dp))
    }
}

@Composable
private fun MonitorReadout(controller: ProgramMonitor, state: MonitorState) {
    Text(stringResource(statusLabel(state.status)))
    val externalReason by controller.externalProgramReason.collectAsStateWithLifecycle()
    externalReason?.let { reason ->
        Text(stringResource(externalProgramReason(reason)), style = MaterialTheme.typography.bodySmall)
    }
    val localReason by controller.localUnavailableReason.collectAsStateWithLifecycle()
    localReason?.let { reason ->
        Text(stringResource(externalProgramReason(reason)), style = MaterialTheme.typography.bodySmall)
    }
    val display = state.display ?: return
    Text(display.name)
    val output = state.size
    if (output != null && output.size == 2) {
        val refresh = NumberFormat.getNumberInstance().format(display.refreshMillihz / 1_000.0)
        Text(stringResource(R.string.program_monitor_surface, output[0], output[1], refresh))
    }
    state.outputSize?.takeIf { it.size == 2 }?.let { renderSize ->
        Text(stringResource(R.string.program_monitor_render_size, renderSize[0], renderSize[1]))
    }
    if (state.status == "active" && !state.pattern) {
        Text(stringResource(signalLabel(state.path)))
        if (state.hdrRejected) Text(stringResource(R.string.program_monitor_hdr_rejected))
        Text(stringResource(R.string.program_monitor_preview_limit), style = MaterialTheme.typography.bodySmall)
    }
    if (state.status == "active" && state.pattern) Text(stringResource(R.string.program_monitor_pattern))
    Text(if (state.dropped == null) stringResource(R.string.program_monitor_dropped_unknown)
        else stringResource(R.string.program_monitor_dropped, state.dropped))
    MonitorEvidence(controller, state)
    Text(stringResource(R.string.program_monitor_link_unknown), style = MaterialTheme.typography.bodySmall)
}

@Composable
private fun MonitorEvidence(controller: ProgramMonitor, state: MonitorState) {
    val numbers = NumberFormat.getNumberInstance().apply { maximumFractionDigits = 1 }
    val unavailable = stringResource(R.string.program_monitor_measurement_unavailable)
    val latency = state.firstSubmissionUs?.let { numbers.format(it / 1_000.0) } ?: unavailable
    val skew = state.submissionSkewUs?.let { numbers.format(it / 1_000.0) } ?: unavailable
    Text(stringResource(R.string.program_monitor_app_timing), style = MaterialTheme.typography.labelMedium)
    Text(stringResource(R.string.program_monitor_first_submission, latency))
    val pts = state.ptsUs?.takeUnless { state.pattern }?.let { numbers.format(it / 1_000.0) } ?: unavailable
    val render = state.renderP95Us?.let { numbers.format(it / 1_000.0) } ?: unavailable
    val timing by controller.localTiming.collectAsStateWithLifecycle()
    val localDrops = timing.realtimeFps?.let { numbers.format(timing.droppedFrames) } ?: unavailable
    val reading by controller.thermal.collectAsStateWithLifecycle()
    val thermal = reading?.let { numbers.format(it.status) } ?: unavailable
    val thermalChanges = reading?.let { numbers.format(it.changes) } ?: unavailable
    Text(stringResource(R.string.program_monitor_submission_skew, skew))
    Text(stringResource(R.string.program_monitor_pts, pts))
    Text(stringResource(R.string.program_monitor_render_p95, render))
    Text(stringResource(R.string.program_monitor_local_drops, localDrops))
    Text(stringResource(R.string.program_monitor_thermal, thermal))
    Text(stringResource(R.string.program_monitor_thermal_changes, thermalChanges))
    val graphics = state.graphicsKib?.let { stringResource(R.string.program_monitor_mebibytes, numbers.format(it / 1_024.0)) }
        ?: unavailable
    Text(stringResource(R.string.program_monitor_gpu_memory, graphics), style = MaterialTheme.typography.bodySmall)
    val drift = state.audioDriftUs?.let { numbers.format(it / 1_000.0) } ?: unavailable
    val worstDrift = state.audioDriftWorstUs?.let { numbers.format(it / 1_000.0) } ?: unavailable
    Text(stringResource(R.string.program_monitor_audio_drift, drift, worstDrift), style = MaterialTheme.typography.bodySmall)
    Text(stringResource(R.string.program_monitor_recovery), style = MaterialTheme.typography.bodySmall)
    val trials = state.firstSubmissionTrials
    Text(if (trials == null) stringResource(R.string.program_monitor_trials_unavailable)
        else stringResource(
            R.string.program_monitor_trials,
            numbers.format(trials.medianUs / 1_000.0),
            numbers.format(trials.p95Us / 1_000.0),
            numbers.format(trials.worstUs / 1_000.0),
        ))
    Text(stringResource(R.string.program_monitor_physical_latency), style = MaterialTheme.typography.bodySmall)
}

@Composable
private fun MonitorViewing(state: MonitorState, select: (String) -> Unit) {
    if (state.path != "sdr") return
    Text(stringResource(R.string.program_monitor_viewing_title), style = MaterialTheme.typography.labelMedium)
    Column(Modifier.selectableGroup()) {
        MonitorChoice(stringResource(R.string.program_monitor_viewing_reference), state.requestedViewing == "reference") {
            select("reference")
        }
        MonitorChoice(stringResource(R.string.program_monitor_viewing_srgb), state.requestedViewing == "srgb") {
            select("srgb")
        }
    }
    val applied = if (state.viewing == "srgb") R.string.program_monitor_viewing_applied else R.string.program_monitor_viewing_reference_applied
    Text(stringResource(applied), style = MaterialTheme.typography.bodySmall)
    if (state.requestedViewing == "srgb" && state.viewing != "srgb") {
        Text(stringResource(R.string.program_monitor_viewing_gpu_only), style = MaterialTheme.typography.bodySmall)
    }
    Text(stringResource(R.string.program_monitor_viewing_note), style = MaterialTheme.typography.bodySmall)
}

@Composable
private fun MonitorMatching(state: MonitorState, change: (Boolean) -> Unit) {
    MonitorSwitch(R.string.program_monitor_matching, state.matching, !state.off, change)
    Text(stringResource(R.string.program_monitor_matching_note), style = MaterialTheme.typography.bodySmall)
    val mode = state.mode
    val source = mode.sourceMillihz
    if (source == null) {
        Text(stringResource(R.string.program_monitor_mode_no_rate), style = MaterialTheme.typography.bodySmall)
        return
    }
    val unavailable = stringResource(R.string.program_monitor_measurement_unavailable)
    val display = state.display?.let { hertz(it.refreshMillihz) } ?: unavailable
    Text(stringResource(R.string.program_monitor_cadence, hertz(source), cadenceText(mode), display))
    Text(modeText(mode), style = MaterialTheme.typography.bodySmall)
}

@Composable
private fun cadenceText(mode: MonitorMode): String = when (mode.cadence) {
    "repeat" -> stringResource(R.string.program_monitor_cadence_repeat, mode.repeats)
    "pulldown32" -> stringResource(R.string.program_monitor_cadence_pulldown)
    "irregular" -> stringResource(R.string.program_monitor_cadence_irregular)
    else -> stringResource(R.string.program_monitor_cadence_unknown)
}

@Composable
private fun modeText(mode: MonitorMode): String = when (mode.reason) {
    "matched" -> stringResource(R.string.program_monitor_mode_matched, hertz(mode.targetMillihz ?: 0))
    "noWholeMode" -> stringResource(R.string.program_monitor_mode_no_whole)
    "noSequenceRate" -> stringResource(R.string.program_monitor_mode_no_rate)
    else -> stringResource(R.string.program_monitor_mode_active)
}

private fun hertz(millihz: Int): String =
    NumberFormat.getNumberInstance().apply { maximumFractionDigits = 3 }.format(millihz / 1_000.0)

@StringRes
private fun statusLabel(status: String): Int = when (status) {
    "off" -> R.string.program_monitor_off
    "opening", "waiting" -> R.string.program_monitor_starting
    "active" -> R.string.program_monitor_active
    "blackout" -> R.string.program_monitor_blackout
    "failed" -> R.string.program_monitor_failed
    "unsupported" -> R.string.program_monitor_unsupported
    "suspended" -> R.string.program_monitor_suspended
    "noPresentation" -> R.string.program_monitor_no_presentation
    "noDisplay" -> R.string.program_monitor_no_display
    else -> R.string.program_monitor_unavailable
}

private const val GRAPHICS_SAMPLE_INTERVAL_MS = 5_000L

@StringRes
private fun signalLabel(path: String): Int = when (path) {
    "sdr" -> R.string.program_monitor_sdr
    "pq" -> R.string.program_monitor_pq
    "hlg" -> R.string.program_monitor_hlg
    "pqInSdr" -> R.string.program_monitor_pq_simulation
    "hlgInSdr" -> R.string.program_monitor_hlg_simulation
    "mixedInSdr" -> R.string.program_monitor_mixed_simulation
    else -> R.string.program_monitor_link_unknown
}
