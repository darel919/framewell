package app.framewell.ui.mediapool

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.ProjectCommand
import app.framewell.model.Bin
import app.framewell.ui.controls.MIN_TOUCH_TARGET

fun movableParents(bins: List<Bin>, bin: Bin): List<Bin> = bins.filter { canMoveBin(bins, bin, it.id) }

fun canMoveBin(bins: List<Bin>, bin: Bin, parentId: String?): Boolean {
    if (parentId == null) return true
    if (bins.none { it.id == parentId }) return false
    return ancestorChain(bins, parentId).none { it == bin.id }
}

private fun ancestorChain(bins: List<Bin>, startId: String): Sequence<String> =
    generateSequence(startId) { id -> bins.firstOrNull { it.id == id }?.parentId }.take(bins.size)

@Composable
fun MoveBinDialogHost(editor: EditorViewModel, dialogs: MediaDialogs, bins: List<Bin>) {
    dialogs.movingBin?.let { bin ->
        MoveBinDialog(
            bin = bin,
            bins = bins,
            onConfirm = { parentId ->
                editor.applyProject(ProjectCommand.UpdateBin(bin.copy(parentId = parentId)))
                dialogs.movingBin = null
            },
            onDismiss = { dialogs.movingBin = null },
        )
    }
}

@Composable
private fun MoveBinDialog(bin: Bin, bins: List<Bin>, onConfirm: (String?) -> Unit, onDismiss: () -> Unit) {
    val targets = remember(bins, bin) { movableParents(bins, bin) }
    var parentId by rememberSaveable { mutableStateOf(bin.parentId) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.bin_move_title)) },
        text = {
            Column(Modifier.selectableGroup()) {
                ParentOption(stringResource(R.string.bin_move_top), parentId == null) { parentId = null }
                targets.forEach { target ->
                    ParentOption(target.name, parentId == target.id) { parentId = target.id }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onConfirm(parentId) }, enabled = parentId != bin.parentId) {
                Text(stringResource(R.string.bin_move_confirm))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun ParentOption(label: String, selected: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = MIN_TOUCH_TARGET)
            .selectable(selected = selected, role = Role.RadioButton, onClick = onSelect)
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(label, modifier = Modifier.padding(start = 8.dp))
    }
}
