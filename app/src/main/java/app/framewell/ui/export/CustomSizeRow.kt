package app.framewell.ui.export

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.export.CustomCheck
import app.framewell.export.CustomProblem
import app.framewell.export.CustomSize
import app.framewell.model.Project
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
internal fun rememberCustomCheck(text: String, sequence: Project): State<CustomCheck> =
    produceState<CustomCheck>(CustomCheck.Blank, text, sequence.width, sequence.height) {
        value = withContext(Dispatchers.Default) { CustomSize.check(text, sequence) }
    }

@Composable
internal fun CustomSizeRow(
    selected: Boolean,
    enabled: Boolean,
    text: String,
    check: CustomCheck,
    onSelect: () -> Unit,
    onText: (String) -> Unit,
) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = 48.dp)
                .selectable(selected = selected, enabled = enabled, role = Role.RadioButton, onClick = onSelect),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            RadioButton(selected = selected, onClick = null, enabled = enabled)
            Text(
                stringResource(R.string.delivery_custom_title),
                style = MaterialTheme.typography.bodyLarge,
                modifier = Modifier.padding(start = 8.dp),
            )
        }
        if (selected) {
            OutlinedTextField(
                value = text,
                onValueChange = onText,
                label = { Text(stringResource(R.string.delivery_custom_short_edge)) },
                supportingText = { Text(supportingText(check)) },
                singleLine = true,
                isError = check is CustomCheck.Invalid,
                enabled = enabled,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

@Composable
private fun supportingText(check: CustomCheck): String = when (check) {
    CustomCheck.Blank -> stringResource(R.string.delivery_custom_hint)
    is CustomCheck.Valid -> stringResource(R.string.delivery_custom_output, check.output.width, check.output.height)
    is CustomCheck.Invalid -> problemText(check.problem)
}

@Composable
private fun problemText(problem: CustomProblem): String = when (problem) {
    CustomProblem.NotANumber -> stringResource(R.string.delivery_custom_error_number)
    CustomProblem.NotEven -> stringResource(R.string.delivery_custom_error_even)
    CustomProblem.OutOfRange -> stringResource(
        R.string.delivery_custom_error_range,
        CustomSize.MIN_SHORT_EDGE,
        CustomSize.MAX_SHORT_EDGE,
    )
    is CustomProblem.ExceedsSequence -> stringResource(R.string.delivery_custom_error_sequence, problem.limit)
    is CustomProblem.EncoderRefuses -> stringResource(
        R.string.delivery_custom_error_encoder,
        problem.output.width,
        problem.output.height,
    )
}
