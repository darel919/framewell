package app.framewell.ui.timeline

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.render.visual.KeyframeSampler
import app.framewell.ui.timeline.keyframes.BezierCurveEditor
import app.framewell.ui.timeline.keyframes.EaseHandles
import app.framewell.ui.timeline.keyframes.easeOf
import app.framewell.ui.timeline.keyframes.editKeys
import app.framewell.ui.timeline.keyframes.keysOf
import app.framewell.ui.timeline.keyframes.labelRes
import app.framewell.ui.timeline.keyframes.moved
import app.framewell.ui.timeline.keyframes.newKeyframe
import app.framewell.ui.timeline.keyframes.range
import app.framewell.ui.timeline.keyframes.updated
import app.framewell.ui.timeline.keyframes.without
import app.framewell.ui.timeline.keyframes.withEase
import app.framewell.ui.timeline.keyframes.withKey
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.TipIconButton
import app.framewell.ui.viewer.formatClock
import app.framewell.ui.viewer.formatDecimal

private const val NO_KEY = -1

@Composable
fun KeyframePanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        val clip = state.selectedClip
        if (clip == null) {
            Text(stringResource(R.string.keyframe_no_clip), style = MaterialTheme.typography.bodyMedium)
        } else {
            KeyframeEditor(editor, preview, clip)
        }
    }
}

@Composable
private fun KeyframeEditor(editor: EditorViewModel, preview: PreviewViewModel, clip: Clip) {
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    var property by remember(clip.id) { mutableStateOf(Animatable.X) }
    var selected by remember(clip.id, property) { mutableIntStateOf(NO_KEY) }
    val keys = clip.keysOf(property)
    val clipTimeUs = (playheadUs - clip.startUs).coerceIn(0L, clip.durationUs)
    val sampler = remember(keys) { KeyframeSampler(keys) }
    val valueAtPlayhead = sampler.sample(clipTimeUs, property.read(clip.transform))
    val hasSelection = selected in keys.indices
    PropertyChips(selectedProperty = property, onSelect = { property = it })
    KeyframeActions(
        valueText = stringResource(R.string.keyframe_value_at_playhead, formatDecimal(valueAtPlayhead)),
        hasSelection = hasSelection,
        onAdd = {
            selected = keys.count { it.timeUs < clipTimeUs }
            editor.editKeys(clip.id, property) { it.withKey(newKeyframe(clipTimeUs, valueAtPlayhead)) }
        },
        onMove = {
            selected = keys.without(selected).count { it.timeUs < clipTimeUs }
            editor.editKeys(clip.id, property) { it.moved(selected, clipTimeUs) }
        },
        onDelete = {
            editor.editKeys(clip.id, property) { it.without(selected) }
            selected = NO_KEY
        },
    )
    KeyChips(keys = keys, selected = selected, onSelect = { selected = it })
    keys.getOrNull(selected)?.let { key ->
        SelectedKeyEditor(editor, clip.id, property, keys, selected, key)
    }
}

@Composable
private fun SelectedKeyEditor(
    editor: EditorViewModel,
    clipId: String,
    property: Animatable,
    keys: List<Keyframe>,
    index: Int,
    key: Keyframe,
) {
    ParamSlider(
        label = stringResource(property.labelRes()),
        value = key.value,
        range = property.range(),
        format = ::formatDecimal,
        onCommit = { value -> editor.editKeys(clipId, property) { it.updated(index) { k -> k.copy(value = value) } } },
    )
    EaseEditor(editor, clipId, property, keys, index)
}

@Composable
private fun PropertyChips(selectedProperty: Animatable, onSelect: (Animatable) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Animatable.entries.forEach { property ->
            FilterChip(
                selected = property == selectedProperty,
                onClick = { onSelect(property) },
                label = { Text(stringResource(property.labelRes())) },
            )
        }
    }
}

@Composable
private fun KeyframeActions(
    valueText: String,
    hasSelection: Boolean,
    onAdd: () -> Unit,
    onMove: () -> Unit,
    onDelete: () -> Unit,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        TipIconButton(icon = Icons.Filled.Add, label = stringResource(R.string.keyframe_add), onClick = onAdd)
        TipIconButton(
            icon = Icons.Filled.Schedule,
            label = stringResource(R.string.keyframe_move_to_playhead),
            onClick = onMove,
            enabled = hasSelection,
        )
        TipIconButton(
            icon = Icons.Filled.Delete,
            label = stringResource(R.string.keyframe_delete),
            onClick = onDelete,
            enabled = hasSelection,
        )
        Text(text = valueText, style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(start = 4.dp))
    }
}

@Composable
private fun KeyChips(keys: List<Keyframe>, selected: Int, onSelect: (Int) -> Unit) {
    if (keys.isEmpty()) {
        Text(stringResource(R.string.keyframe_empty), style = MaterialTheme.typography.bodySmall)
        return
    }
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        keys.forEachIndexed { index, key ->
            FilterChip(
                selected = index == selected,
                onClick = { onSelect(index) },
                label = { Text(formatClock(key.timeUs)) },
            )
        }
    }
}

@Composable
private fun EaseEditor(editor: EditorViewModel, clipId: String, property: Animatable, keys: List<Keyframe>, index: Int) {
    val handles = keys.easeOf(index)
    if (handles == null) {
        Text(stringResource(R.string.keyframe_ease_needs_next), style = MaterialTheme.typography.bodySmall)
        return
    }
    BezierCurveEditor(
        handles = handles,
        onCommit = { edited -> editor.editKeys(clipId, property) { it.withEase(index, edited) } },
    )
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        TextButton(onClick = { editor.editKeys(clipId, property) { it.withEase(index, EaseHandles.Linear) } }) {
            Text(stringResource(R.string.keyframe_ease_linear))
        }
        TextButton(onClick = { editor.editKeys(clipId, property) { it.withEase(index, EaseHandles.Smooth) } }) {
            Text(stringResource(R.string.keyframe_ease_smooth))
        }
    }
}
