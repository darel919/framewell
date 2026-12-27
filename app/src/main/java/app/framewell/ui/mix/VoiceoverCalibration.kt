package app.framewell.ui.mix

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.ui.viewer.PreviewViewModel

@Composable
internal fun VoiceoverCalibration(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    voiceover: VoiceoverViewModel,
    enabled: Boolean,
    offsetUs: Long?,
) {
    var instructions by rememberSaveable { mutableStateOf(false) }
    val request = rememberMicPermission(editor) { voiceover.measure(editor, preview) }
    val calibrating by voiceover.calibrating.collectAsStateWithLifecycle()
    val offset = if (offsetUs == null) stringResource(R.string.mix_voiceover_offset_estimate)
        else stringResource(R.string.mix_voiceover_offset_measured, offsetUs / 1_000.0)
    Text(offset, style = MaterialTheme.typography.bodySmall)
    TextButton(onClick = { instructions = true }, enabled = enabled, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(if (calibrating) R.string.mix_voiceover_calibrating else R.string.mix_voiceover_calibrate))
    }
    if (instructions) {
        AlertDialog(
            onDismissRequest = { instructions = false },
            title = { Text(stringResource(R.string.mix_voiceover_calibrate)) },
            text = { Text(stringResource(R.string.mix_voiceover_calibration_instructions)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        instructions = false
                        request()
                    },
                    enabled = enabled,
                    modifier = Modifier.heightIn(min = 48.dp),
                ) { Text(stringResource(R.string.mix_voiceover_calibration_start)) }
            },
            dismissButton = {
                TextButton(onClick = { instructions = false }, modifier = Modifier.heightIn(min = 48.dp)) {
                    Text(stringResource(android.R.string.cancel))
                }
            },
        )
    }
}

@Composable
internal fun rememberMicPermission(editor: EditorViewModel, action: () -> Unit): () -> Unit {
    val context = LocalContext.current
    val start by rememberUpdatedState(action)
    val deniedTitle = stringResource(R.string.mix_voiceover_permission_title)
    val deniedDetail = stringResource(R.string.mix_voiceover_permission_denied)
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) start() else editor.post(UserMessage.Blocker(deniedTitle, deniedDetail))
    }
    return {
        if (ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            start()
        } else {
            launcher.launch(Manifest.permission.RECORD_AUDIO)
        }
    }
}

@Composable
internal fun rememberVoiceoverRecordAction(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    voiceover: VoiceoverViewModel,
): (String?) -> Unit {
    var retakeId by rememberSaveable { mutableStateOf<String?>(null) }
    val request = rememberMicPermission(editor) {
        val group = retakeId?.let { editor.state.value.view.clipById(it) }
        if (retakeId == null || group != null) voiceover.start(editor, preview, group)
    }
    return { id ->
        retakeId = id
        request()
    }
}
