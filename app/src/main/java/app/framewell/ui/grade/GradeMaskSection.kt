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
import app.framewell.model.GradeMask
import app.framewell.model.MaskShape
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.inspector.editClip
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.formatDecimal

private const val MIN_MASK_SIZE = 0.01f
private const val MAX_MASK_ROTATION = 180f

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
    ParamSlider(
        label = stringResource(R.string.mask_center_x),
        value = mask.centerX,
        range = 0f..1f,
        format = ::formatDecimal,
        onCommit = { value -> edit { it.copy(centerX = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.mask_center_y),
        value = mask.centerY,
        range = 0f..1f,
        format = ::formatDecimal,
        onCommit = { value -> edit { it.copy(centerY = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.mask_width),
        value = mask.width,
        range = MIN_MASK_SIZE..1f,
        format = ::formatDecimal,
        onCommit = { value -> edit { it.copy(width = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.mask_height),
        value = mask.height,
        range = MIN_MASK_SIZE..1f,
        format = ::formatDecimal,
        onCommit = { value -> edit { it.copy(height = value) } },
    )
}

@Composable
private fun MaskShapeSliders(mask: GradeMask, edit: MaskEdit) {
    ParamSlider(
        label = stringResource(R.string.mask_rotation),
        value = mask.rotation,
        range = -MAX_MASK_ROTATION..MAX_MASK_ROTATION,
        format = { value -> "%.0f".format(value) },
        onCommit = { value -> edit { it.copy(rotation = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.mask_feather),
        value = mask.feather,
        range = 0f..1f,
        format = ::formatDecimal,
        onCommit = { value -> edit { it.copy(feather = value) } },
    )
}

@StringRes
private fun MaskShape.labelRes(): Int = when (this) {
    MaskShape.rectangle -> R.string.mask_shape_rectangle
    MaskShape.ellipse -> R.string.mask_shape_ellipse
}
