package app.framewell.ui.export

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.export.ExportRange

@Composable
internal fun RangeSection(
    draft: RangeDraft,
    input: RangeInput,
    selection: ExportRange?,
    onDraft: (RangeDraft) -> Unit,
) {
    val invalid = input as? RangeInput.Invalid
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.delivery_range_title), style = MaterialTheme.typography.titleSmall)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            RangeField(
                label = R.string.delivery_range_in,
                value = draft.inText,
                isError = invalid != null,
                modifier = Modifier.weight(1f),
                onValue = { onDraft(draft.copy(inText = it)) },
            )
            RangeField(
                label = R.string.delivery_range_out,
                value = draft.outText,
                isError = invalid != null,
                modifier = Modifier.weight(1f),
                onValue = { onDraft(draft.copy(outText = it)) },
            )
        }
        invalid?.let { problem ->
            Text(
                stringResource(problem.message),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.error,
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(
                onClick = { selection?.let { onDraft(RangeDraft.of(it)) } },
                enabled = selection != null,
            ) {
                Text(stringResource(R.string.delivery_range_use_selection))
            }
            OutlinedButton(
                onClick = { onDraft(RangeDraft()) },
                enabled = draft != RangeDraft(),
            ) {
                Text(stringResource(R.string.delivery_range_whole))
            }
        }
    }
}

@Composable
private fun RangeField(
    label: Int,
    value: String,
    isError: Boolean,
    modifier: Modifier,
    onValue: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValue,
        label = { Text(stringResource(label)) },
        singleLine = true,
        isError = isError,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
        modifier = modifier,
    )
}
