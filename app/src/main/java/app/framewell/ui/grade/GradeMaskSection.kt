package app.framewell.ui.grade

import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.model.GradeMask
import app.framewell.model.MaskShape
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.inspector.editClip

private typealias MaskEdit = ((GradeMask) -> GradeMask) -> Unit

@Composable
fun GradeMaskSection(clip: Clip, editor: EditorViewModel) {
    val mask = clip.mask
    Text(stringResource(R.string.mask_title), style = MaterialTheme.typography.labelLarge)
    SwitchRow(stringResource(R.string.mask_enable), mask != null) { enabled ->
        editor.editClip(clip.id) { it.copy(mask = if (enabled) GradeMask() else null) }
    }
    if (mask != null) MaskControls(clipId = clip.id, mask = mask, editor = editor)
}

@Composable
private fun MaskControls(clipId: String, mask: GradeMask, editor: EditorViewModel) {
    val edit: MaskEdit = { change ->
        editor.editClip(clipId) { clip -> clip.copy(mask = clip.mask?.let(change)) }
    }
    ChoiceChips(
        options = MaskShape.entries,
        selected = mask.shape,
        labelOf = { stringResource(it.labelRes()) },
        onSelect = { shape -> edit { it.copy(shape = shape) } },
    )
    MaskPositionSliders(mask = mask, edit = edit)
    MaskShapeSliders(mask = mask, edit = edit)
    SwitchRow(stringResource(R.string.mask_invert), mask.invert) { inverted ->
        edit { it.copy(invert = inverted) }
    }
    TextButton(onClick = { edit { GradeMask() } }) {
        Text(stringResource(R.string.mask_reset))
    }
}

@Composable
private fun MaskPositionSliders(mask: GradeMask, edit: MaskEdit) {
    ValueSlider(EffectDeclarations.Mask.centerX, mask.centerX) { value -> edit { it.copy(centerX = value) } }
    ValueSlider(EffectDeclarations.Mask.centerY, mask.centerY) { value -> edit { it.copy(centerY = value) } }
    ValueSlider(EffectDeclarations.Mask.width, mask.width) { value -> edit { it.copy(width = value) } }
    ValueSlider(EffectDeclarations.Mask.height, mask.height) { value -> edit { it.copy(height = value) } }
}

@Composable
private fun MaskShapeSliders(mask: GradeMask, edit: MaskEdit) {
    ValueSlider(EffectDeclarations.Mask.rotation, mask.rotation) { value -> edit { it.copy(rotation = value) } }
    ValueSlider(EffectDeclarations.Mask.feather, mask.feather) { value -> edit { it.copy(feather = value) } }
}

@StringRes
private fun MaskShape.labelRes(): Int = when (this) {
    MaskShape.rectangle -> R.string.mask_shape_rectangle
    MaskShape.ellipse -> R.string.mask_shape_ellipse
}
