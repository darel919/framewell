package app.framewell.ui.export

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Interchange
import app.framewell.export.ExportPreset
import app.framewell.export.ExportService
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.feedback.openExternal

@Composable
fun ExportScreen(editor: EditorViewModel, starter: ExportStarter, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val exportState by ExportService.state.collectAsStateWithLifecycle()
    var selectedId by rememberSaveable { mutableStateOf<String?>(null) }
    var audioOnly by rememberSaveable { mutableStateOf(false) }
    val selected = starter.presets?.firstOrNull { it.id == selectedId } ?: starter.defaultPreset
    Column(modifier) {
        LazyColumn(
            modifier = Modifier.weight(1f),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            optionItems(
                audioOnly = audioOnly,
                onAudioOnly = { audioOnly = it },
                canStart = selected != null,
                onStart = { selected?.let { starter.start(ExportRequest.Render(it, audioOnly)) } },
            )
            presetItems(
                presets = starter.presets,
                selectedId = selected?.id,
                enabled = !audioOnly,
                onSelect = { selectedId = it.id },
            )
            timelineItems(onExport = starter.start)
        }
        ExportStatusPanel(
            state = exportState,
            onCancel = { ExportService.cancel(context) },
            onOpen = { uri -> openExternal(context, editor, viewIntent(uri)) },
        )
    }
}

private fun LazyListScope.optionItems(
    audioOnly: Boolean,
    onAudioOnly: (Boolean) -> Unit,
    canStart: Boolean,
    onStart: () -> Unit,
) {
    item(key = "audio-only") {
        SwitchRow(stringResource(R.string.export_audio_only), audioOnly) { onAudioOnly(it) }
    }
    item(key = "start") {
        Button(onClick = onStart, enabled = canStart) { Text(stringResource(R.string.export_start)) }
    }
}

private fun LazyListScope.presetItems(
    presets: List<ExportPreset>?,
    selectedId: String?,
    enabled: Boolean,
    onSelect: (ExportPreset) -> Unit,
) {
    item(key = "presets-title") {
        Text(stringResource(R.string.export_presets_title), style = MaterialTheme.typography.titleSmall)
    }
    when {
        presets == null -> item(key = "presets-loading") {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }
        presets.isEmpty() -> item(key = "presets-empty") {
            Text(stringResource(R.string.export_no_presets), style = MaterialTheme.typography.bodyMedium)
        }
        else -> items(presets, key = { it.id }) { preset ->
            PresetRow(
                preset = preset,
                selected = preset.id == selectedId,
                enabled = enabled,
                onSelect = { onSelect(preset) },
            )
        }
    }
}

private fun LazyListScope.timelineItems(onExport: (ExportRequest) -> Unit) {
    item(key = "timeline-title") {
        Text(stringResource(R.string.export_timeline_title), style = MaterialTheme.typography.titleSmall)
    }
    item(key = "timeline-formats") {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Interchange.entries.forEach { format ->
                OutlinedButton(onClick = { onExport(ExportRequest.Timeline(format)) }) {
                    Text(stringResource(format.labelRes()))
                }
            }
        }
    }
}

@Composable
private fun PresetRow(preset: ExportPreset, selected: Boolean, enabled: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .selectable(selected = selected, enabled = enabled, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null, enabled = enabled)
        Text(
            preset.label,
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.padding(start = 8.dp),
        )
    }
}

private fun Interchange.labelRes(): Int = when (this) {
    Interchange.edl -> R.string.export_format_edl
    Interchange.otio -> R.string.export_format_otio
    Interchange.fcpxml -> R.string.export_format_fcpxml
}

private fun viewIntent(uri: Uri): Intent = Intent(Intent.ACTION_VIEW)
    .setData(uri)
    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
