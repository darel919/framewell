package app.framewell.ui.sequences

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.engine.ProjectCommand

private val MaxChipWidth = 200.dp

@Composable
fun SequenceControl(state: EditorState, editor: EditorViewModel, modifier: Modifier = Modifier) {
    var menuOpen by remember { mutableStateOf(false) }
    var action by rememberSaveable { mutableStateOf<SequenceAction?>(null) }
    Box(modifier) {
        AssistChip(
            onClick = { menuOpen = true },
            label = { Text(state.view.sequenceName, maxLines = 1, overflow = TextOverflow.Ellipsis) },
            trailingIcon = { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) },
            enabled = !state.session.readOnly,
            modifier = Modifier.widthIn(max = MaxChipWidth),
        )
        SequenceMenu(
            expanded = menuOpen,
            entries = sequenceEntries(state.view),
            onDismiss = { menuOpen = false },
            onSwitch = { id -> if (id != state.view.sequenceId) editor.applyProject(ProjectCommand.SwitchSequence(id)) },
            onAction = { action = it },
        )
    }
    SequenceDialogs(action, state, editor, onDone = { action = null })
}
