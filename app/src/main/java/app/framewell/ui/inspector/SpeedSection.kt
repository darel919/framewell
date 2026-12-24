package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider

private const val MIN_SPEED = 0.1f
private const val MAX_SPEED = 10f

@Composable
fun SpeedSection(clip: Clip, editor: EditorViewModel, edit: ClipEdit) {
    InspectorSection(R.string.inspector_speed) {
        ValueSlider(stringResource(R.string.speed_label), clip.speed, MIN_SPEED..MAX_SPEED) { speed ->
            editor.apply(Command.SetSpeed(clip.id, speed))
        }
        SwitchRow(stringResource(R.string.speed_smooth_retime), clip.smoothRetime) { flag ->
            edit { it.copy(smoothRetime = flag) }
        }
        ConformControls(clip, editor)
    }
}
