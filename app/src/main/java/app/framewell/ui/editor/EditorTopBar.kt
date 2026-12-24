package app.framewell.ui.editor

import androidx.compose.foundation.layout.Column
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.ui.controls.IconActionButton

private const val COMPACT_WIDTH_DP = 600

@Composable
fun EditorTopBar(
    state: EditorState,
    onClose: () -> Unit,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onQuickExport: (() -> Unit)?,
    onOpenSettings: () -> Unit,
) {
    TopAppBar(
        title = { ProjectTitle(state.view.name, state.view.frameRate) },
        navigationIcon = {
            IconActionButton(
                icon = Icons.AutoMirrored.Filled.ArrowBack,
                name = stringResource(R.string.close_project_name),
                detail = stringResource(R.string.close_project_detail),
                onClick = onClose,
            )
        },
        actions = {
            HistoryButtons(state, onUndo, onRedo)
            QuickExportButton(onQuickExport)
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
private fun ProjectTitle(name: String, frameRate: Float) {
    Column {
        Text(name, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(
            stringResource(R.string.top_bar_fps, frameRateLabel(frameRate)),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun QuickExportButton(onClick: (() -> Unit)?) {
    if (LocalConfiguration.current.screenWidthDp < COMPACT_WIDTH_DP) {
        IconActionButton(
            icon = Icons.Filled.FileUpload,
            name = stringResource(R.string.quick_export),
            detail = stringResource(R.string.quick_export_detail),
            onClick = { onClick?.invoke() },
            enabled = onClick != null,
        )
        return
    }
    FilledTonalButton(
        onClick = { onClick?.invoke() },
        enabled = onClick != null,
        modifier = Modifier.padding(end = 4.dp),
    ) {
        Icon(Icons.Filled.FileUpload, contentDescription = null, modifier = Modifier.size(ButtonDefaults.IconSize))
        Spacer(Modifier.width(ButtonDefaults.IconSpacing))
        Text(stringResource(R.string.quick_export))
    }
}

private fun frameRateLabel(fps: Float): String = if (fps % 1f == 0f) fps.toInt().toString() else "%.2f".format(fps)
