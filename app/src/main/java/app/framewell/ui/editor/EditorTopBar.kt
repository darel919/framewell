package app.framewell.ui.editor

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.Redo
import androidx.compose.material.icons.automirrored.filled.Undo
import androidx.compose.material.icons.filled.FileUpload
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.sequences.SequenceControl
import app.framewell.ui.viewer.PreviewViewModel

@Composable
fun EditorTopBar(
    state: EditorState,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    compact: Boolean,
    onClose: () -> Unit,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onExport: () -> Unit,
    onOpenSettings: () -> Unit,
) {
    TopAppBar(
        title = { ProjectTitle(state, editor, preview, showSequence = !compact) },
        navigationIcon = {
            IconActionButton(
                icon = Icons.AutoMirrored.Filled.ArrowBack,
                name = stringResource(R.string.close_project_name),
                detail = stringResource(R.string.close_project_detail),
                onClick = onClose,
            )
        },
        actions = {
            EffectsToggleButton(preview)
            HistoryButtons(state, onUndo, onRedo)
            ExportButton(onExport)
            IconActionButton(
                icon = Icons.Filled.Settings,
                name = stringResource(R.string.settings_title),
                detail = stringResource(R.string.settings_detail),
                onClick = onOpenSettings,
            )
        },
    )
}

@Composable
private fun HistoryButtons(state: EditorState, onUndo: () -> Unit, onRedo: () -> Unit) {
    IconActionButton(
        icon = Icons.AutoMirrored.Filled.Undo,
        name = stringResource(R.string.undo_name),
        detail = stringResource(R.string.undo_detail),
        onClick = onUndo,
        enabled = state.session.canUndo,
    )
    IconActionButton(
        icon = Icons.AutoMirrored.Filled.Redo,
        name = stringResource(R.string.redo_name),
        detail = stringResource(R.string.redo_detail),
        onClick = onRedo,
        enabled = state.session.canRedo,
    )
}

@Composable
private fun ProjectTitle(state: EditorState, editor: EditorViewModel, preview: PreviewViewModel, showSequence: Boolean) {
    Column {
        Text(state.view.name, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (showSequence) SequenceControl(state, editor)
            FrameRateReadout(timelineFps = state.view.frameRate, preview = preview)
        }
    }
}

@Composable
private fun ExportButton(onClick: () -> Unit) {
    if (LocalConfiguration.current.screenWidthDp < COMPACT_WIDTH_DP) {
        IconActionButton(
            icon = Icons.Filled.FileUpload,
            name = stringResource(R.string.workspace_export),
            detail = stringResource(R.string.editor_export_detail),
            onClick = onClick,
        )
    } else {
        FilledTonalButton(
            onClick = onClick,
            modifier = Modifier.padding(end = 4.dp),
        ) {
            Icon(Icons.Filled.FileUpload, contentDescription = null, modifier = Modifier.size(ButtonDefaults.IconSize))
            Spacer(Modifier.width(ButtonDefaults.IconSpacing))
            Text(stringResource(R.string.workspace_export))
        }
    }
}
