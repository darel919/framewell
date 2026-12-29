package app.framewell.ui.mediapool

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.ProjectCommand
import app.framewell.model.Bin
import app.framewell.model.Media
import app.framewell.ui.feedback.ConfirmDialog

class MediaDialogs {
    var keywordsFor by mutableStateOf<Media?>(null)
    var removing by mutableStateOf<Media?>(null)
    var newBinSmart by mutableStateOf<Boolean?>(null)
    var renamingBin by mutableStateOf<Bin?>(null)
    var movingBin by mutableStateOf<Bin?>(null)
}

@Composable
fun MediaPoolDialogs(editor: EditorViewModel, dialogs: MediaDialogs) {
    dialogs.keywordsFor?.let { media ->
        KeywordsDialog(
            media = media,
            onSave = { keywords ->
                editor.applyProject(ProjectCommand.UpdateMedia(media.copy(keywords = keywords)))
                dialogs.keywordsFor = null
            },
            onDismiss = { dialogs.keywordsFor = null },
        )
    }
    dialogs.removing?.let { media ->
        ConfirmDialog(
            title = stringResource(R.string.media_remove_title),
            text = stringResource(R.string.media_remove_detail, media.name),
            confirmLabel = stringResource(R.string.action_remove),
            onConfirm = {
                editor.applyProject(ProjectCommand.RemoveMedia(media.id))
                dialogs.removing = null
            },
            onDismiss = { dialogs.removing = null },
        )
    }
    dialogs.newBinSmart?.let { smart ->
        NewBinDialog(
            smart = smart,
            onConfirm = { name, query ->
                editor.applyProject(ProjectCommand.AddBin(Bin(name = name, smartQuery = query)))
                dialogs.newBinSmart = null
            },
            onDismiss = { dialogs.newBinSmart = null },
        )
    }
    dialogs.renamingBin?.let { bin ->
        RenameBinDialog(
            bin = bin,
            onConfirm = { name ->
                editor.applyProject(ProjectCommand.UpdateBin(bin.copy(name = name)))
                dialogs.renamingBin = null
            },
            onDismiss = { dialogs.renamingBin = null },
        )
    }
}

@Composable
private fun KeywordsDialog(media: Media, onSave: (List<String>) -> Unit, onDismiss: () -> Unit) {
    var text by rememberSaveable { mutableStateOf(media.keywords.joinToString(", ")) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.keywords_title, media.name)) },
        text = {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                label = { Text(stringResource(R.string.keywords_label)) },
                supportingText = { Text(stringResource(R.string.keywords_hint)) },
                singleLine = true,
            )
        },
        confirmButton = {
            TextButton(onClick = { onSave(parseKeywords(text)) }) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

private fun parseKeywords(raw: String): List<String> =
    raw.split(',').map { it.trim() }.filter { it.isNotEmpty() }.distinct()

@Composable
private fun NewBinDialog(smart: Boolean, onConfirm: (String, String?) -> Unit, onDismiss: () -> Unit) {
    var name by rememberSaveable { mutableStateOf("") }
    var query by rememberSaveable { mutableStateOf("") }
    val canCreate = name.isNotBlank() && (!smart || query.isNotBlank())
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(if (smart) R.string.bin_new_smart_name else R.string.bin_new_name)) },
        text = {
            Column {
                BinNameField(name) { name = it }
                if (smart) {
                    OutlinedTextField(
                        value = query,
                        onValueChange = { query = it },
                        singleLine = true,
                        label = { Text(stringResource(R.string.smart_query_label)) },
                        supportingText = { Text(stringResource(R.string.smart_query_hint)) },
                    )
                }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onConfirm(name.trim(), if (smart) query.trim() else null) },
                enabled = canCreate,
            ) { Text(stringResource(R.string.action_create)) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun RenameBinDialog(bin: Bin, onConfirm: (String) -> Unit, onDismiss: () -> Unit) {
    var name by rememberSaveable { mutableStateOf(bin.name) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.bin_rename_title)) },
        text = { BinNameField(name) { name = it } },
        confirmButton = {
            TextButton(onClick = { onConfirm(name.trim()) }, enabled = name.isNotBlank()) {
                Text(stringResource(R.string.action_save))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun BinNameField(name: String, onChange: (String) -> Unit) {
    OutlinedTextField(
        value = name,
        onValueChange = onChange,
        singleLine = true,
        label = { Text(stringResource(R.string.bin_name_label)) },
    )
}
