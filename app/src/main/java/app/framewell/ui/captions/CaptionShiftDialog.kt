package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.ClipMove
import app.framewell.model.Project

private class ShiftFormState {
    var direction by mutableStateOf(ShiftDirection.later)
    var amountText by mutableStateOf("")
}

@Composable
fun CaptionShiftDialog(
    view: Project,
    clipIds: Set<String>,
    onApply: (List<ClipMove>) -> Unit,
    onDismiss: () -> Unit,
) {
    val form = remember { ShiftFormState() }
    val deltaUs = shiftDeltaUs(form.direction, form.amountText)
    val plan = deltaUs?.let { planCaptionShift(view, clipIds, it) }
    val ready = (plan as? ShiftPlan.Ready)?.takeIf { it.moves.isNotEmpty() }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.captions_shift_title)) },
        text = { ShiftFields(form, clipIds.size, invalidAmount = deltaUs == null, blocked = plan as? ShiftPlan.Blocked) },
        confirmButton = {
            TextButton(onClick = { ready?.let { onApply(it.moves) } }, enabled = ready != null) {
                Text(stringResource(R.string.captions_shift_apply))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}

@Composable
private fun ShiftFields(form: ShiftFormState, count: Int, invalidAmount: Boolean, blocked: ShiftPlan.Blocked?) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(pluralStringResource(R.plurals.captions_shift_count, count, count))
        RadioChoice(
            label = stringResource(R.string.captions_shift_later),
            selected = form.direction == ShiftDirection.later,
            onSelect = { form.direction = ShiftDirection.later },
        )
        RadioChoice(
            label = stringResource(R.string.captions_shift_earlier),
            selected = form.direction == ShiftDirection.earlier,
            onSelect = { form.direction = ShiftDirection.earlier },
        )
        AmountField(form, invalid = invalidAmount)
        blocked?.let { Text(shiftBlockText(it.reason), color = MaterialTheme.colorScheme.error) }
    }
}

@Composable
private fun AmountField(form: ShiftFormState, invalid: Boolean) {
    OutlinedTextField(
        value = form.amountText,
        onValueChange = { form.amountText = it },
        label = { Text(stringResource(R.string.captions_shift_amount_label)) },
        isError = invalid,
        supportingText = { if (invalid) Text(stringResource(R.string.caption_duration_error)) },
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun shiftBlockText(reason: ShiftBlock): String = when (reason) {
    ShiftBlock.BeforeStart -> stringResource(R.string.captions_shift_before_start)
    ShiftBlock.Overlap -> stringResource(R.string.captions_shift_overlap)
    ShiftBlock.Missing -> stringResource(R.string.captions_shift_missing)
    is ShiftBlock.Locked -> stringResource(R.string.captions_shift_locked, reason.trackName)
}
