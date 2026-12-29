package app.framewell.ui.inspector

import androidx.compose.foundation.layout.Row
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.engine.CorePreset
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.viewer.PreviewViewModel
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

private const val MIN_SPEED = 0.1f
private const val MAX_SPEED = 10f

@Composable
fun SpeedSection(clip: Clip, media: Media?, editor: EditorViewModel, preview: PreviewViewModel, edit: ClipEdit) {
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    val keyed = clip.speedKeys.isNotEmpty()
    InspectorSection(R.string.inspector_speed) {
        if (keyed) {
            Text(stringResource(R.string.speed_keys_active), style = MaterialTheme.typography.bodySmall)
            OutlinedButton(onClick = { editor.apply(Command.ClearSpeedKeys(clip.id)) }) {
                Text(stringResource(R.string.speed_keys_clear))
            }
        } else {
            ValueSlider(stringResource(R.string.speed_label), clip.speed, MIN_SPEED..MAX_SPEED) { speed ->
                editor.apply(Command.SetSpeed(clip.id, speed))
            }
        }
        SwitchRow(stringResource(R.string.speed_smooth_retime), clip.smoothRetime) { flag ->
            edit { it.copy(smoothRetime = flag) }
        }
        ReverseControls(clip, media, editor)
        if (!keyed) ConformControls(clip, editor)
        SpeedKeyControls(clip, editor, playheadUs)
    }
}

@Composable
private fun ReverseControls(clip: Clip, media: Media?, editor: EditorViewModel) {
    val available = remember(clip, media) {
        askCore("reference", "canReverse") {
            put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
            media?.let { put("media", CoreJson.format.encodeToJsonElement(Media.serializer(), it)) }
        }.jsonPrimitive.boolean
    }
    if (!available) return
    SwitchRow(stringResource(R.string.speed_reverse), clip.reversed) { reversed ->
        editor.apply(Command.SetClipReverse(clip.id, reversed))
    }
    if (clip.reversed) {
        Text(stringResource(R.string.speed_reverse_audio_muted), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun SpeedKeyControls(clip: Clip, editor: EditorViewModel, playheadUs: Long) {
    val offsetUs = playheadUs - clip.startUs
    if (offsetUs !in 0..clip.durationUs) {
        Text(stringResource(R.string.speed_keys_outside), style = MaterialTheme.typography.bodySmall)
        return
    }
    val speedHere = remember(clip, offsetUs) { speedAtPlayhead(clip, playheadUs) }
    val keyHere = clip.speedKeys.any { it.timeUs == offsetUs }
    ValueSlider(stringResource(R.string.speed_at_playhead), speedHere, MIN_SPEED..MAX_SPEED) { speed ->
        editor.apply(Command.SetSpeedKey(clip.id, playheadUs, speed, CorePreset.EaseInOut))
    }
    Row {
        OutlinedButton(
            onClick = { editor.apply(Command.SetSpeedKey(clip.id, playheadUs, speedHere, CorePreset.EaseInOut)) },
            enabled = !keyHere,
        ) { Text(stringResource(R.string.speed_key_add)) }
        OutlinedButton(
            onClick = { editor.apply(Command.RemoveSpeedKey(clip.id, playheadUs)) },
            enabled = keyHere,
        ) { Text(stringResource(R.string.speed_key_remove)) }
    }
}

private fun speedAtPlayhead(clip: Clip, playheadUs: Long): Float = askCore("reference", "speedAt") {
    put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
    put("timelineUs", playheadUs)
}.jsonPrimitive.float
