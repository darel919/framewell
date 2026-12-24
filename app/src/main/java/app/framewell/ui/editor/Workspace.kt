package app.framewell.ui.editor

import androidx.annotation.StringRes
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AutoFixHigh
import androidx.compose.material.icons.filled.ClosedCaption
import androidx.compose.material.icons.filled.ContentCut
import androidx.compose.material.icons.filled.GraphicEq
import androidx.compose.material.icons.filled.Palette
import androidx.compose.ui.graphics.vector.ImageVector
import app.framewell.R

enum class Workspace(val icon: ImageVector, @StringRes val labelRes: Int) {
    Edit(Icons.Filled.ContentCut, R.string.workspace_edit),
    Color(Icons.Filled.Palette, R.string.workspace_color),
    Audio(Icons.Filled.GraphicEq, R.string.workspace_audio),
    Captions(Icons.Filled.ClosedCaption, R.string.workspace_captions),
    Effects(Icons.Filled.AutoFixHigh, R.string.workspace_effects),
}
