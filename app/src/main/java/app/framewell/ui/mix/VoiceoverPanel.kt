package app.framewell.ui.mix

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.viewer.MeterBar
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.TipIconButton

@Composable
fun VoiceoverPanel(editor: EditorViewModel, preview: PreviewViewModel, voiceover: VoiceoverViewModel) {
    val editorState by editor.state.collectAsStateWithLifecycle()
    val recording by voiceover.recording.collectAsStateWithLifecycle()
    val busy by voiceover.busy.collectAsStateWithLifecycle()
    val offset by voiceover.measuredOffsetUs.collectAsStateWithLifecycle()
    val canRecord = editorState.isOpen && !editorState.session.readOnly && !busy
    val record = rememberVoiceoverRecordAction(editor, preview, voiceover)
    val onRecord = { if (recording) voiceover.stop(editor, preview) else record(null) }
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(stringResource(R.string.mix_voiceover), style = MaterialTheme.typography.labelLarge)
        VoiceoverMeter(voiceover, recording, !busy && (recording || canRecord), onRecord)
        Text(stringResource(R.string.mix_input, voiceover.inputName()), style = MaterialTheme.typography.bodySmall)
        VoiceoverCalibration(editor, preview, voiceover, !busy && !recording, offset)
        HeadphoneMonitoring(voiceover)
        VoiceoverTakes(editorState.view, editor, canRecord && !recording, record)
    }
}

@Composable
private fun VoiceoverMeter(voiceover: VoiceoverViewModel, recording: Boolean, enabled: Boolean, onRecord: () -> Unit) {
    val level by voiceover.levelDb.collectAsStateWithLifecycle()
    val clipping by voiceover.clipping.collectAsStateWithLifecycle()
    Row(verticalAlignment = Alignment.CenterVertically) {
        TipIconButton(
            icon = if (recording) Icons.Filled.Stop else Icons.Filled.Mic,
            label = stringResource(if (recording) R.string.mix_voiceover_stop else R.string.mix_voiceover_record),
            onClick = onRecord,
            enabled = enabled,
            selected = recording,
        )
        MeterBar(levelDb = level, modifier = Modifier.weight(1f).fillMaxWidth().height(8.dp))
    }
    if (clipping) {
        Text(
            text = stringResource(R.string.mix_voiceover_clipping),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.error,
        )
    }
}

@Composable
private fun HeadphoneMonitoring(voiceover: VoiceoverViewModel) {
    var monitoring by rememberSaveable { mutableStateOf(false) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Switch(
            checked = monitoring,
            onCheckedChange = { enabled ->
                monitoring = enabled
                voiceover.setHeadphoneMonitoring(enabled)
            },
            modifier = Modifier.heightIn(min = 48.dp),
        )
        Text(stringResource(R.string.mix_headphone_monitoring), style = MaterialTheme.typography.bodySmall)
    }
}
