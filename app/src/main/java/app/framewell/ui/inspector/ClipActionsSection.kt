package app.framewell.ui.inspector

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.timeline.rippleDeleteCommands
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import kotlin.math.roundToInt

private const val MIN_SPLIT = 0.05f
private const val MAX_SPLIT = 0.95f

@Composable
fun ClipActionsSection(clip: Clip, editor: EditorViewModel) {
    var splitFraction by remember(clip.id) { mutableStateOf(0.5f) }
    val readout = stringResource(R.string.split_position_readout, (splitFraction * 100).roundToInt())
    InspectorSection(R.string.inspector_clip_actions) {
        SwitchRow(
            label = stringResource(R.string.clip_enabled),
            checked = clip.enabled,
            onCheckedChange = { editor.apply(Command.SetClipEnabled(clip.id, it)) },
        )
        Text(readout, style = MaterialTheme.typography.bodyMedium)
        Slider(
            value = splitFraction,
            onValueChange = { splitFraction = it },
            valueRange = MIN_SPLIT..MAX_SPLIT,
            modifier = Modifier.fillMaxWidth().semantics { contentDescription = readout },
        )
        Button(
            onClick = { editor.apply(Command.Split(clip.id, clip.startUs + (clip.durationUs * splitFraction).toLong())) },
            modifier = Modifier.fillMaxWidth(),
        ) { Text(stringResource(R.string.split_clip)) }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { editor.apply(Command.RemoveClip(clip.id, ripple = false)) }) {
                Text(stringResource(R.string.delete_clip))
            }
            OutlinedButton(onClick = { editor.applyAll(rippleDeleteCommands(editor.state.value.view, listOf(clip.id))) }) {
                Text(stringResource(R.string.ripple_delete_clip))
            }
        }
    }
}
