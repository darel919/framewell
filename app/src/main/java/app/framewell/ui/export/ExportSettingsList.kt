package app.framewell.ui.export

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.engine.Interchange
import app.framewell.export.CustomCheck
import app.framewell.export.ExportPreset
import app.framewell.export.ExportRange
import app.framewell.export.ExportStatus
import app.framewell.export.OutputSize
import app.framewell.export.outputFor
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.SwitchRow

@Composable
internal fun ExportSettingsList(
    starter: ExportStarter,
    state: ExportSettingsState,
    sequence: Project,
    selection: ExportRange?,
    queueActions: QueueActions,
    modifier: Modifier = Modifier,
) {
    val queue by ExportStatus.queue.collectAsStateWithLifecycle()
    LazyColumn(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        item(key = "export-images") {
            SwitchRow(stringResource(R.string.export_image_title), state.images) { state.images = it }
        }
        if (state.images) {
            item(key = "image-settings") {
                ImageSequenceSettings(sequence, state.input, starter.start)
            }
        } else {
            videoItems(starter, state, sequence)
        }
        rangeItem(draft = state.draft, input = state.input, selection = selection, onDraft = { state.draft = it })
        queueItems(jobs = queue, actions = queueActions)
        timelineItems(onExport = starter.start)
    }
}

private fun LazyListScope.videoItems(starter: ExportStarter, state: ExportSettingsState, sequence: Project) {
    val policy = sequence.activeSequence.colourPolicy
    val master = when (policy.intent) {
        ColourIntent.pq -> "pq"
        ColourIntent.hlg -> "hlg"
        ColourIntent.rec709 -> "rec709"
        ColourIntent.automatic -> policy.automaticMaster?.let {
            when (it) {
                ColourIntent.rec709 -> "rec709"
                ColourIntent.pq -> "pq"
                ColourIntent.hlg -> "hlg"
                else -> null
            }
        }
    }
    val hdrMaster = master?.takeIf { it == "pq" || it == "hlg" }
    startItem(canStart = state.canStart, onStart = { state.request()?.let(starter.start) })
    queueButtonsItem(
        enabled = state.canStart && !state.saveToFolder,
        folder = state.saveToFolder,
        onQueue = { stems -> state.request()?.let { starter.queue(it, stems) } },
    )
    state.selected?.let { preset ->
        bitrateItem(
            preset = preset,
            bitrate = state.bitrateOf(preset),
            durationUs = state.span?.durationUs ?: sequence.durationUs,
            audioOnly = state.audioOnly,
            onBitrate = state::overrideBitrate,
        )
    }
    state.selected?.takeIf { it.hdr && !state.audioOnly }?.let {
        item(key = "hdr-disclosure") {
            Text(stringResource(R.string.export_metadata_hdr), style = MaterialTheme.typography.bodySmall)
        }
    }
    if (!policy.legacy && !state.audioOnly && state.selected?.hdr == false && hdrMaster != null) {
        item(key = "hdr-master-sdr-delivery-mismatch") {
            Text(
                stringResource(
                    R.string.export_delivery_transform_mismatch,
                    deliveryLabel(hdrMaster),
                    stringResource(R.string.colour_rec709),
                ),
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
    if (
        state.selected?.hdr == true && !state.audioOnly &&
        !policy.legacy && master != null
    ) {
        item(key = "hdr-delivery-transfer") {
            val deliveryNote = if (master == "rec709") {
                stringResource(R.string.export_hdr_delivery_note)
            } else {
                stringResource(R.string.export_hdr_sequence_delivery_note, deliveryLabel(master))
            }
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(stringResource(R.string.export_hdr_delivery_title), style = MaterialTheme.typography.titleSmall)
                Text(deliveryNote, style = MaterialTheme.typography.bodySmall)
                ChoiceChips(
                    options = listOf("pq", "hlg"),
                    selected = state.deliveryTransfer,
                    labelOf = { deliveryLabel(it) },
                    onSelect = { state.deliveryTransfer = it },
                )
                if (master == "rec709") {
                    Text(
                        stringResource(R.string.export_hdr_delivery_mismatch, deliveryLabel(state.deliveryTransfer)),
                        style = MaterialTheme.typography.bodySmall,
                    )
                } else if (master != state.deliveryTransfer) {
                    Text(
                        stringResource(
                            R.string.export_delivery_transform_mismatch,
                            deliveryLabel(master),
                            deliveryLabel(state.deliveryTransfer),
                        ),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
    audioOnlyItem(audioOnly = state.audioOnly, onAudioOnly = { state.audioOnly = it })
    folderItem(saveToFolder = state.saveToFolder, onSaveToFolder = { state.saveToFolder = it })
    presetItems(
        presets = starter.presets,
        sequence = sequence,
        selectedId = if (state.customOn) null else state.selected?.id,
        enabled = !state.audioOnly,
        onSelect = state::choose,
    )
    customItem(
        selected = state.customOn,
        enabled = !state.audioOnly,
        text = state.customText,
        check = state.customCheck,
        onSelect = { state.customOn = true },
        onText = { state.customText = it },
    )
}

private fun LazyListScope.startItem(canStart: Boolean, onStart: () -> Unit) {
    item(key = "start") {
        Button(onClick = onStart, enabled = canStart, modifier = Modifier.fillMaxWidth()) {
            Text(stringResource(R.string.export_start))
        }
    }
}

private fun LazyListScope.queueButtonsItem(enabled: Boolean, folder: Boolean, onQueue: (Boolean) -> Unit) {
    item(key = "queue-buttons") {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(
                    onClick = { onQueue(false) },
                    enabled = enabled,
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                ) {
                    Text(stringResource(R.string.export_queue_add))
                }
                OutlinedButton(
                    onClick = { onQueue(true) },
                    enabled = enabled,
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                ) {
                    Text(stringResource(R.string.export_queue_add_stems))
                }
            }
            if (folder) {
                Text(stringResource(R.string.export_queue_folder_unsupported), style = MaterialTheme.typography.bodySmall)
            }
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
    sequence: Project,
    selectedId: String?,
    enabled: Boolean,
    onSelect: (ExportPreset) -> Unit,
) {
    item(key = "presets-title") {
        Text(stringResource(R.string.export_presets_title), style = MaterialTheme.typography.titleSmall)
    }
    item(key = "presets-note") {
        Text(stringResource(R.string.delivery_presets_note), style = MaterialTheme.typography.bodySmall)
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
                output = preset.outputFor(sequence),
                selected = preset.id == selectedId,
                enabled = enabled,
                onSelect = { onSelect(preset) },
            )
        }
    }
}

private fun LazyListScope.customItem(
    selected: Boolean,
    enabled: Boolean,
    text: String,
    check: CustomCheck,
    onSelect: () -> Unit,
    onText: (String) -> Unit,
) {
    item(key = "custom-size") {
        CustomSizeRow(
            selected = selected,
            enabled = enabled,
            text = text,
            check = check,
            onSelect = onSelect,
            onText = onText,
        )
    }
}

private fun LazyListScope.rangeItem(
    draft: RangeDraft,
    input: RangeInput,
    selection: ExportRange?,
    onDraft: (RangeDraft) -> Unit,
) {
    item(key = "range") {
        RangeSection(draft = draft, input = input, selection = selection, onDraft = onDraft)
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
private fun PresetRow(
    preset: ExportPreset,
    output: OutputSize?,
    selected: Boolean,
    enabled: Boolean,
    onSelect: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .selectable(selected = selected, enabled = enabled, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null, enabled = enabled)
        Column(Modifier.padding(start = 8.dp)) {
            Text(presetTitle(preset), style = MaterialTheme.typography.bodyLarge)
            output?.let { size ->
                Text(
                    stringResource(R.string.delivery_size, size.width, size.height),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

@Composable
private fun deliveryLabel(transfer: String): String =
    stringResource(
        when (transfer) {
            "pq" -> R.string.export_hdr_delivery_pq
            "hlg" -> R.string.export_hdr_delivery_hlg
            else -> R.string.colour_rec709
        },
    )

@Composable
private fun presetTitle(preset: ExportPreset): String =
    if (preset.delivery == null) preset.label else stringResource(R.string.delivery_provisional_label, preset.label)

private fun Interchange.labelRes(): Int = when (this) {
    Interchange.edl -> R.string.export_format_edl
    Interchange.otio -> R.string.export_format_otio
    Interchange.fcpxml -> R.string.export_format_fcpxml
}
