package app.framewell.ui.sequences

import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import app.framewell.R

@Composable
fun SequenceNameField(name: String, onChange: (String) -> Unit, modifier: Modifier = Modifier) {
    val blank = name.isBlank()
    OutlinedTextField(
        value = name,
        onValueChange = onChange,
        label = { Text(stringResource(R.string.sequence_name_label)) },
        singleLine = true,
        isError = blank,
        supportingText = { if (blank) Text(stringResource(R.string.sequence_name_required)) },
        modifier = modifier,
    )
}
