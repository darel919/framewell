package app.framewell.ui.sequences

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.engine.ProjectCommand
import app.framewell.ui.feedback.ConfirmDialog
import kotlinx.coroutines.flow.StateFlow

@Composable
fun SequenceDialogs(action: SequenceAction?, state: EditorState, editor: EditorViewModel, playhead: StateFlow<Long>, onDone: () -> Unit) {
    val view = state.view
    val commit: (ProjectCommand) -> Unit = { command ->
        editor.applyProject(command)
        onDone()
    }
    val changeRate: (Command) -> Unit = { command ->
        editor.applyTo(view.sequenceId, command)
        onDone()
    }
    when (action) {
        null -> Unit
        SequenceAction.Create -> CreateSequenceDialog(
            defaultName = stringResource(R.string.sequence_default_name, sequenceEntries(view).size + 1),
            onConfirm = commit,
            onDismiss = onDone,
        )
        SequenceAction.Duplicate -> NameSequenceDialog(
            title = R.string.sequence_duplicate_title,
            initialName = stringResource(R.string.sequence_copy_name, view.sequenceName),
            confirmLabel = R.string.action_create,
            onConfirm = { commit(ProjectCommand.DuplicateSequence(view.sequenceId, it)) },
            onDismiss = onDone,
        )
        SequenceAction.Rename -> NameSequenceDialog(
            title = R.string.sequence_rename_title,
            initialName = view.sequenceName,
            confirmLabel = R.string.action_save,
            onConfirm = { name ->
                if (name == view.sequenceName) onDone() else commit(ProjectCommand.RenameSequence(view.sequenceId, name))
            },
            onDismiss = onDone,
        )
        SequenceAction.ChangeRate -> SequenceRateDialog(
            current = view.rate,
            onConfirm = changeRate,
            onDismiss = onDone,
        )
        SequenceAction.Master -> SequenceMasterDialog(view, editor, playhead, onDone)
        SequenceAction.Delete -> ConfirmDialog(
            title = stringResource(R.string.sequence_delete_title, view.sequenceName),
            text = stringResource(R.string.sequence_delete_detail),
            confirmLabel = stringResource(R.string.sequence_delete_action),
            onConfirm = { commit(ProjectCommand.RemoveSequence(view.sequenceId)) },
            onDismiss = onDone,
        )
    }
}
