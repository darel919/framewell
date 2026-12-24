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
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.ui.timeline.keyframes.BezierCurveEditor
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.KeyframeIconButton
import app.framewell.ui.timeline.keyframes.deleteKey
import app.framewell.ui.timeline.keyframes.easeOf
import app.framewell.ui.timeline.keyframes.setEase
import app.framewell.ui.viewer.formatClock

@Composable
internal fun PropertyDetail(context: KeyframeContext, property: Animatable, keys: List<Keyframe>, base: Float) {
    val selected = context.ui.selection?.takeIf { it.property == property }?.index?.takeIf { it in keys.indices }
    Column(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (keys.isEmpty()) {
            Text(stringResource(R.string.keyframes_graph_empty), style = MaterialTheme.typography.bodySmall)
        } else {
            ValueGraph(context, property, keys, base, selected)
        }
        if (selected == null) {
            Text(stringResource(R.string.keyframes_select_hint), style = MaterialTheme.typography.bodySmall)
        } else {
            SelectedKeyEditor(context, property, keys, selected)
        }
    }
}

@Composable
private fun SelectedKeyEditor(context: KeyframeContext, property: Animatable, keys: List<Keyframe>, index: Int) {
    val clipId = context.clip.id
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            text = stringResource(R.string.keyframes_selected, formatClock(keys[index].timeUs)),
            style = MaterialTheme.typography.labelLarge,
            modifier = Modifier.weight(1f),
        )
        KeyframeIconButton(
            label = stringResource(R.string.keyframe_delete),
            onClick = {
                context.editor.deleteKey(clipId, property, index)
                context.ui.clearSelection()
            },
        ) {
            Icon(Icons.Filled.Delete, contentDescription = null)
        }
    }
    val handles = keys.easeOf(index)
    if (handles == null) {
        Text(stringResource(R.string.keyframe_ease_needs_next), style = MaterialTheme.typography.bodySmall)
    } else {
        EasePresetRow(current = handles, onSelect = { context.editor.setEase(clipId, property, index, it) })
        BezierCurveEditor(handles = handles, onCommit = { context.editor.setEase(clipId, property, index, it) })
    }
}
