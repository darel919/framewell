package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.TextStyle
import app.framewell.ui.time.secondsTextToUs
import app.framewell.ui.time.usToSecondsText
import app.framewell.ui.titles.TextStyleControls

private class CaptionFormState(initial: Clip) {
    var content by mutableStateOf(initial.text?.content.orEmpty())
    var startText by mutableStateOf(usToSecondsText(initial.startUs))
    var durationText by mutableStateOf(usToSecondsText(initial.durationUs))
    var style by mutableStateOf(initial.text ?: TextStyle())

    val startUs: Long? get() = secondsTextToUs(startText)
    val durationUs: Long? get() = secondsTextToUs(durationText)?.takeIf { it > 0L }
    val isValid: Boolean get() = content.isNotBlank() && startUs != null && durationUs != null

    fun applyTo(clip: Clip): Clip? {
        val start = startUs ?: return null
        val duration = durationUs ?: return null
        return clip.copy(
            startUs = start,
            durationUs = duration,
            text = style.copy(content = content.trim()),
        )
    }
}

@Composable
fun CaptionEditorDialog(initial: Clip, onSave: (Clip) -> Unit, onDismiss: () -> Unit) {
    val form = remember(initial) { CaptionFormState(initial) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.caption_editor_title)) },
        text = {
            Column(
                verticalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.verticalScroll(rememberScrollState()),
            ) {
                CaptionTextField(form)
                CaptionTimingFields(form)
                TextStyleControls(form.style) { form.style = it }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { form.applyTo(initial)?.let(onSave) },
                enabled = form.isValid,
            ) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}

@Composable
private fun CaptionTextField(form: CaptionFormState) {
    OutlinedTextField(
        value = form.content,
        onValueChange = { form.content = it },
        label = { Text(stringResource(R.string.caption_text_label)) },
        minLines = 2,
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun CaptionTimingFields(form: CaptionFormState) {
    val startError = stringResource(R.string.caption_start_error)
    val durationError = stringResource(R.string.caption_duration_error)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedTextField(
            value = form.startText,
            onValueChange = { form.startText = it },
            label = { Text(stringResource(R.string.caption_start_label)) },
            isError = form.startUs == null,
            supportingText = { if (form.startUs == null) Text(startError) },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            singleLine = true,
            modifier = Modifier.weight(1f),
        )
        OutlinedTextField(
            value = form.durationText,
            onValueChange = { form.durationText = it },
            label = { Text(stringResource(R.string.caption_duration_label)) },
            isError = form.durationUs == null,
            supportingText = { if (form.durationUs == null) Text(durationError) },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            singleLine = true,
            modifier = Modifier.weight(1f),
        )
    }
}
