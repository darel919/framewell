package app.framewell.ui.timeline.keyframes.detail

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.ui.timeline.keyframes.BezierCurveEditor
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.KeyframeIconButton
import app.framewell.ui.timeline.keyframes.deleteKey
import app.framewell.ui.timeline.keyframes.easeOf
import app.framewell.ui.timeline.keyframes.holds
import app.framewell.ui.timeline.keyframes.segmentStarts
import app.framewell.ui.timeline.keyframes.setEase
import app.framewell.ui.timeline.keyframes.setHold
import app.framewell.ui.viewer.formatClock

@Composable
internal fun PropertyDetail(context: KeyframeContext, property: Animatable, keys: List<Keyframe>, base: Float) {
    val selected = context.selectedIndices(property, keys)
    Column(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (keys.isEmpty()) {
            Text(stringResource(R.string.keyframes_graph_empty), style = MaterialTheme.typography.bodySmall)
        } else {
            ValueGraph(context, property, keys, base, selected)
        }
        if (selected.isEmpty()) {
            Text(stringResource(R.string.keyframes_select_hint), style = MaterialTheme.typography.bodySmall)
        } else {
            SelectedKeyEditor(context, property, keys, selected)
        }
    }
}

private fun KeyframeContext.selectedIndices(property: Animatable, keys: List<Keyframe>): Set<Int> =
    ui.selection?.takeIf { it.property == property }?.indices.orEmpty().filterTo(linkedSetOf()) { it in keys.indices }

@Composable
private fun SelectedKeyEditor(context: KeyframeContext, property: Animatable, keys: List<Keyframe>, selected: Set<Int>) {
    val clipId = context.clip.id
    val segments = keys.segmentStarts(selected)
    SelectionHeader(context, property, keys, selected)
    val primary = segments.lastOrNull()
    val handles = primary?.let { keys.easeOf(it) }
    if (primary == null || handles == null) {
        Text(stringResource(R.string.keyframe_ease_needs_next), style = MaterialTheme.typography.bodySmall)
        return
    }
    EasePresetRow(
        active = EasePreset.of(keys[primary], handles),
        onSelect = { context.editor.applyPreset(clipId, property, segments, it) },
    )
    if (selected.size == 1 && !keys[primary].holds()) {
        BezierCurveEditor(handles = handles, onCommit = { context.editor.setEase(clipId, property, segments, it) })
    }
    if (selected.size == 1) {
        Text(stringResource(R.string.keyframes_select_more_hint), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun SelectionHeader(context: KeyframeContext, property: Animatable, keys: List<Keyframe>, selected: Set<Int>) {
    val clipId = context.clip.id
    val single = selected.singleOrNull()
    val title = if (single == null) {
        stringResource(R.string.keyframes_selected_count, selected.size)
    } else {
        stringResource(R.string.keyframes_selected, formatClock(keys[single].timeUs))
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(text = title, style = MaterialTheme.typography.labelLarge, modifier = Modifier.weight(1f))
        if (single != null) {
            KeyframeIconButton(
                label = stringResource(R.string.keyframe_delete),
                onClick = {
                    context.editor.deleteKey(clipId, property, single)
                    context.ui.clearSelection()
                },
            ) {
                Icon(Icons.Filled.Delete, contentDescription = null)
            }
        }
    }
}

private fun EditorViewModel.applyPreset(clipId: String, property: Animatable, indices: Set<Int>, preset: EasePreset) {
    val handles = preset.handles
    if (handles == null) setHold(clipId, property, indices) else setEase(clipId, property, indices, handles)
}
