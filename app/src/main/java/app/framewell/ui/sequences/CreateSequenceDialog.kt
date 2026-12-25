package app.framewell.ui.sequences

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.ProjectCommand
import app.framewell.ui.controls.ChoiceChips

private val SizeOptions: List<FrameSize?> = FrameSize.entries + null

@Composable
fun CreateSequenceDialog(defaultName: String, onConfirm: (ProjectCommand) -> Unit, onDismiss: () -> Unit) {
    var name by rememberSaveable { mutableStateOf(defaultName) }
    var size by rememberSaveable { mutableStateOf<FrameSize?>(FrameSize.Landscape) }
    var rate by rememberSaveable { mutableStateOf(FrameRate.Fps30) }
    var width by rememberSaveable { mutableStateOf(FrameSize.Landscape.width.toString()) }
    var height by rememberSaveable { mutableStateOf(FrameSize.Landscape.height.toString()) }
    val command = addSequenceCommand(name, size, rate, width, height)
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.sequence_create_title)) },
        text = {
            Column(
                modifier = Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SequenceNameField(name, onChange = { name = it }, modifier = Modifier.fillMaxWidth())
                SizeSection(
                    size = size,
                    onSize = { size = it },
                    width = width,
                    onWidth = { width = it },
                    height = height,
                    onHeight = { height = it },
                )
                RateSection(rate = rate, onRate = { rate = it })
            }
        },
        confirmButton = {
            TextButton(onClick = { command?.let(onConfirm) }, enabled = command != null) {
                Text(stringResource(R.string.action_create))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun SizeSection(
    size: FrameSize?,
    onSize: (FrameSize?) -> Unit,
    width: String,
    onWidth: (String) -> Unit,
    height: String,
    onHeight: (String) -> Unit,
) {
    SectionLabel(R.string.sequence_frame_size)
    ChoiceChips(
        options = SizeOptions,
        selected = size,
        labelOf = { option -> stringResource(option?.label ?: R.string.sequence_size_custom) },
        onSelect = onSize,
    )
    if (size == null) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            SideField(R.string.sequence_width_label, width, onWidth, Modifier.weight(1f))
            SideField(R.string.sequence_height_label, height, onHeight, Modifier.weight(1f))
        }
    }
}

@Composable
private fun RateSection(rate: FrameRate, onRate: (FrameRate) -> Unit) {
    SectionLabel(R.string.sequence_frame_rate)
    ChoiceChips(
        options = FrameRate.entries,
        selected = rate,
        labelOf = { stringResource(it.label) },
        onSelect = onRate,
    )
}

@Composable
private fun SectionLabel(@StringRes label: Int) {
    Text(stringResource(label), style = MaterialTheme.typography.labelLarge)
}

@Composable
private fun SideField(@StringRes label: Int, value: String, onChange: (String) -> Unit, modifier: Modifier) {
    val invalid = parseSide(value) == null
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        label = { Text(stringResource(label)) },
        isError = invalid,
        supportingText = { if (invalid) Text(stringResource(R.string.sequence_size_invalid)) },
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        singleLine = true,
        modifier = modifier,
    )
}

private fun addSequenceCommand(
    name: String,
    size: FrameSize?,
    rate: FrameRate,
    width: String,
    height: String,
): ProjectCommand.AddSequence? {
    val trimmed = name.trim()
    val w = size?.width ?: parseSide(width)
    val h = size?.height ?: parseSide(height)
    if (trimmed.isEmpty() || w == null || h == null) return null
    return ProjectCommand.AddSequence(trimmed, rate.num, rate.den, w, h)
}
