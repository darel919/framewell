package app.framewell.ui.inspector

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.ui.controls.SwitchRow

@Composable
fun GeneratorSection(clip: Clip, edit: ClipEdit) {
    val generator = clip.generator ?: return
    InspectorSection(R.string.inspector_generator) {
        SwitchRow(stringResource(R.string.generator_reference_tone), generator.referenceTone) { on ->
            edit { it.copy(generator = it.generator?.copy(referenceTone = on)) }
        }
        Text(
            stringResource(R.string.generator_reference_tone_detail),
            style = MaterialTheme.typography.bodySmall,
        )
    }
}
