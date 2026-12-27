package app.framewell.ui.sequences

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.TextButton
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.engine.ProjectCommand
import app.framewell.model.ColourIntent
import kotlinx.coroutines.flow.StateFlow

private val MaxChipWidth = 200.dp

@Composable
fun SequenceControl(state: EditorState, editor: EditorViewModel, playhead: StateFlow<Long>, modifier: Modifier = Modifier) {
    var menuOpen by remember { mutableStateOf(false) }
    var action by rememberSaveable { mutableStateOf<SequenceAction?>(null) }
    Box(modifier) {
        AssistChip(
            onClick = { menuOpen = true },
            label = {
                Column {
                    Text(state.view.sequenceName, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(stringResource(masterLabel(state.view.activeSequence.colourPolicy)))
                }
            },
            trailingIcon = { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) },
            enabled = !state.session.readOnly,
            modifier = Modifier.widthIn(max = MaxChipWidth).heightIn(min = 48.dp),
        )
        SequenceMenu(
            expanded = menuOpen,
            entries = sequenceEntries(state.view),
            onDismiss = { menuOpen = false },
            onSwitch = { id -> if (id != state.view.sequenceId) editor.applyProject(ProjectCommand.SwitchSequence(id)) },
            onAction = { action = it },
        )
    }
    SequenceDialogs(action, state, editor, playhead, onDone = { action = null })
    if (!state.session.readOnly) PendingMasterPrompt(state, action == null) { action = SequenceAction.Master }
}

@Composable
private fun PendingMasterPrompt(state: EditorState, visible: Boolean, onSettings: () -> Unit) {
    var prompted by rememberSaveable(state.view.id) { mutableStateOf(arrayListOf<String>()) }
    val policy = state.view.activeSequence.colourPolicy
    val pendingId = policy.pendingMediaId ?: return
    if (policy.legacy || policy.intent != ColourIntent.automatic) return
    val key = "${state.view.sequenceId}/$pendingId"
    if (key in prompted || !visible) return
    val dismiss = { prompted = ArrayList(prompted + key) }
    val name = state.view.mediaById(pendingId)?.name ?: pendingId
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.colour_pending_title)) },
        text = { Text(stringResource(R.string.colour_pending, name)) },
        confirmButton = {
            TextButton(modifier = Modifier.heightIn(min = 48.dp), onClick = { dismiss(); onSettings() }) {
                Text(stringResource(R.string.colour_sequence_settings))
            }
        },
        dismissButton = {
            TextButton(modifier = Modifier.heightIn(min = 48.dp), onClick = dismiss) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )
}
