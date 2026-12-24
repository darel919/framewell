package app.framewell.ui.editor

import androidx.annotation.StringRes
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ClosedCaption
import androidx.compose.material.icons.filled.ContentCut
import androidx.compose.material.icons.filled.FileUpload
import androidx.compose.material.icons.filled.GraphicEq
import androidx.compose.material.icons.filled.Palette
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import app.framewell.R

enum class Workspace(val icon: ImageVector, @StringRes val labelRes: Int) {
    Edit(Icons.Filled.ContentCut, R.string.workspace_edit),
    Color(Icons.Filled.Palette, R.string.workspace_color),
    Audio(Icons.Filled.GraphicEq, R.string.workspace_audio),
    Captions(Icons.Filled.ClosedCaption, R.string.workspace_captions),
    Export(Icons.Filled.FileUpload, R.string.workspace_export),
}

@Composable
fun WorkspaceBar(selected: Workspace, onSelect: (Workspace) -> Unit) {
    NavigationBar {
        Workspace.entries.forEach { workspace ->
            NavigationBarItem(
                selected = workspace == selected,
                onClick = { onSelect(workspace) },
                icon = { Icon(workspace.icon, contentDescription = null) },
                label = { Text(stringResource(workspace.labelRes)) },
            )
        }
    }
}
