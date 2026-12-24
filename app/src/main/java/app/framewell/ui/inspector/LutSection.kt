package app.framewell.ui.inspector

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.feedback.launchReporting
import java.io.File

@Composable
fun LutSection(clip: Clip, directory: File?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var pendingClipId by remember { mutableStateOf<String?>(null) }
    val pickLut = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val target = pendingClipId
        if (uri != null && target != null && directory != null) {
            scope.launchReporting(context, editor, R.string.lut_import_failed) {
                val path = LutImporter.import(context, directory, uri)
                editor.editClip(target) { it.copy(lutPath = path) }
            }
        }
    }
    InspectorSection(R.string.inspector_lut) {
        Text(clip.lutPath?.let { File(it).name } ?: stringResource(R.string.lut_none))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(
                onClick = {
                    pendingClipId = clip.id
                    pickLut.launch(arrayOf("*/*"))
                },
                enabled = directory != null,
            ) { Text(stringResource(R.string.lut_import)) }
            if (clip.lutPath != null) {
                TextButton(onClick = { editor.editClip(clip.id) { it.copy(lutPath = null) } }) {
                    Text(stringResource(R.string.lut_remove))
                }
            }
        }
        if (clip.lutPath != null) {
            ValueSlider(stringResource(R.string.lut_intensity), clip.lutIntensity, 0f..1f) { value ->
                editor.editClip(clip.id) { it.copy(lutIntensity = value) }
            }
        }
    }
}
