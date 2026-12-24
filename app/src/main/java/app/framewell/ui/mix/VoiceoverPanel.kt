package app.framewell.ui.mix

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.ui.viewer.MeterBar
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.TipIconButton

private val METER_HEIGHT = 8.dp

@Composable
fun VoiceoverPanel(editor: EditorViewModel, preview: PreviewViewModel, voiceover: VoiceoverViewModel) {
    val recording by voiceover.recording.collectAsStateWithLifecycle()
    val level by voiceover.levelDb.collectAsStateWithLifecycle()
    val clipping by voiceover.clipping.collectAsStateWithLifecycle()
    val inputName = remember(recording) { voiceover.inputName() }
    val onRecord = rememberRecordAction(editor, preview, voiceover, recording)
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(stringResource(R.string.mix_voiceover), style = MaterialTheme.typography.labelLarge)
        Row(verticalAlignment = Alignment.CenterVertically) {
            TipIconButton(
                icon = if (recording) Icons.Filled.Stop else Icons.Filled.Mic,
                label = stringResource(if (recording) R.string.mix_voiceover_stop else R.string.mix_voiceover_record),
                onClick = onRecord,
                selected = recording,
            )
            MeterBar(levelDb = level, modifier = Modifier.weight(1f).fillMaxWidth().height(METER_HEIGHT))
        }
        Text(stringResource(R.string.mix_input, inputName), style = MaterialTheme.typography.bodySmall)
        if (clipping) {
            Text(
                text = stringResource(R.string.mix_voiceover_clipping),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.error,
            )
        }
        HeadphoneMonitoring(voiceover)
    }
}

@Composable
private fun rememberRecordAction(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    voiceover: VoiceoverViewModel,
    recording: Boolean,
): () -> Unit {
    val context = LocalContext.current
    val denied = stringResource(R.string.mix_voiceover_permission_denied)
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) {
            startTake(editor, preview, voiceover)
        } else {
            editor.post(UserMessage.Toast(denied))
        }
    }
    return {
        when {
            recording -> {
                voiceover.stop(editor)
                preview.pause()
            }
            hasMicPermission(context) -> startTake(editor, preview, voiceover)
            else -> permission.launch(Manifest.permission.RECORD_AUDIO)
        }
    }
}

private fun startTake(editor: EditorViewModel, preview: PreviewViewModel, voiceover: VoiceoverViewModel) {
    voiceover.start(editor, preview.positionUs.value)
    preview.play()
}

private fun hasMicPermission(context: Context): Boolean =
    ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

@Composable
private fun HeadphoneMonitoring(voiceover: VoiceoverViewModel) {
    var monitoring by remember { mutableStateOf(false) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Switch(
            checked = monitoring,
            onCheckedChange = { enabled ->
                monitoring = enabled
                voiceover.setHeadphoneMonitoring(enabled)
            },
        )
        Text(stringResource(R.string.mix_headphone_monitoring), style = MaterialTheme.typography.bodySmall)
    }
}
