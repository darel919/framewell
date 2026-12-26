package app.framewell.ui.effects

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.insertOverlay
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.EffectDeclarations
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.inspector.InspectorSection
import app.framewell.ui.inspector.editClip

private const val ADJUSTMENT_DURATION_US = 3_000_000L

@Composable
fun AddAdjustmentButton(anchor: Clip?, editor: EditorViewModel) {
    val name = stringResource(R.string.timeline_adjustment_default)
    OutlinedButton(
        onClick = { editor.insertOverlay(adjustmentOver(anchor, name)) },
        modifier = Modifier.fillMaxWidth(),
    ) {
        Text(stringResource(R.string.effects_add_adjustment))
    }
}

@Composable
fun LayerOpacity(clip: Clip, editor: EditorViewModel) {
    InspectorSection(R.string.effects_layer) {
        ValueSlider(stringResource(R.string.transform_opacity), clip.transform.opacity, EffectDeclarations.Opacity.opacity.range) { value ->
            editor.editClip(clip.id) { it.copy(transform = it.transform.copy(opacity = value)) }
        }
    }
}

private fun adjustmentOver(anchor: Clip?, name: String): Clip = Clip(
    kind = ClipKind.adjustment,
    name = name,
    startUs = anchor?.startUs ?: 0L,
    durationUs = anchor?.durationUs?.takeIf { it > 0L } ?: ADJUSTMENT_DURATION_US,
)
