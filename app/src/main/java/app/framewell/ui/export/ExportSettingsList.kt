package app.framewell.ui.export

import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.Interchange
import app.framewell.export.ExportPreset
import app.framewell.ui.controls.SwitchRow

@Composable
internal fun ExportSettingsList(starter: ExportStarter, durationUs: Long, modifier: Modifier = Modifier) {
    var selectedId by rememberSaveable { mutableStateOf<String?>(null) }
    var audioOnly by rememberSaveable { mutableStateOf(false) }
    var saveToFolder by rememberSaveable { mutableStateOf(false) }
    val selected = starter.presets?.firstOrNull { it.id == selectedId } ?: starter.defaultPreset
    var bitrateOverride by rememberSaveable(selected?.id) { mutableStateOf<Int?>(null) }
    LazyColumn(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        startItem(
            canStart = selected != null,
            onStart = {
                selected?.let { preset ->
                    starter.start(
                        ExportRequest.Render(preset, audioOnly, bitrateOverride ?: preset.videoBitrate, saveToFolder),
                    )
                }
            },
        )
        selected?.let { preset ->
            bitrateItem(
                preset = preset,
                bitrate = bitrateOverride ?: preset.videoBitrate,
                durationUs = durationUs,
                audioOnly = audioOnly,
                onBitrate = { bitrateOverride = it },
            )
        }
        audioOnlyItem(audioOnly = audioOnly, onAudioOnly = { audioOnly = it })
        folderItem(saveToFolder = saveToFolder, onSaveToFolder = { saveToFolder = it })
        presetItems(
            presets = starter.presets,
            selectedId = selected?.id,
            enabled = !audioOnly,
            onSelect = { selectedId = it.id },
        )
        timelineItems(onExport = starter.start)
    }
}

private fun LazyListScope.startItem(canStart: Boolean, onStart: () -> Unit) {
    item(key = "start") {
        Button(onClick = onStart, enabled = canStart, modifier = Modifier.fillMaxWidth()) {
            Text(stringResource(R.string.export_start))
        }
    }
}

private fun LazyListScope.audioOnlyItem(audioOnly: Boolean, onAudioOnly: (Boolean) -> Unit) {
    item(key = "audio-only") {
        SwitchRow(stringResource(R.string.export_audio_only), audioOnly) { onAudioOnly(it) }
    }
}

private fun LazyListScope.folderItem(saveToFolder: Boolean, onSaveToFolder: (Boolean) -> Unit) {
    item(key = "save-to-folder") {
        SwitchRow(stringResource(R.string.publish_folder_switch), saveToFolder) { onSaveToFolder(it) }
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

private fun LazyListScope.bitrateItem(
    preset: ExportPreset,
    bitrate: Int,
    durationUs: Long,
    audioOnly: Boolean,
    onBitrate: (Int) -> Unit,
) {
    item(key = "bitrate") {
        VideoBitrateSection(
            bitrate = bitrate,
            range = preset.videoBitrateRange,
            durationUs = durationUs,
            audioOnly = audioOnly,
            onBitrate = onBitrate,
        )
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
