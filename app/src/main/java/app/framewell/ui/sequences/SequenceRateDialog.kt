package app.framewell.ui.sequences

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.Command
import app.framewell.model.Rate
import app.framewell.ui.controls.ChoiceChips

@Composable
fun SequenceRateDialog(current: Rate, onConfirm: (Command) -> Unit, onDismiss: () -> Unit) {
    var chosen by rememberSaveable { mutableStateOf(FrameRate.of(current)) }
    val changed = chosen?.let { !it.rate.sameAs(current) } ?: false
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.sequence_rate_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(stringResource(R.string.sequence_rate_note), style = MaterialTheme.typography.bodyMedium)
                ChoiceChips(
                    options = FrameRate.entries,
                    selected = chosen,
                    labelOf = { stringResource(it.label) },
                    onSelect = { chosen = it },
                )
            }
        },
        confirmButton = {
            TextButton(
                onClick = { chosen?.let { onConfirm(Command.SetSequenceRate(it.num, it.den)) } },
                enabled = changed,
            ) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}
