package app.framewell.ui.controls

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ui.viewer.TipIconButton

private val SlotWidth = 48.dp

class ToolbarItem(
    val icon: ImageVector,
    val label: String,
    val onClick: () -> Unit,
    val enabled: Boolean = true,
    val selected: Boolean = false,
    val tint: Color? = null,
)

private fun densityCap(width: Dp): Int = when {
    width < 600.dp -> 5
    width < 840.dp -> 7
    width < 1280.dp -> 10
    else -> 16
}

@Composable
fun AdaptiveToolbar(items: List<ToolbarItem>, modifier: Modifier = Modifier) {
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val slots = minOf((maxWidth / SlotWidth).toInt(), densityCap(maxWidth)).coerceAtLeast(1)
        val shown = if (items.size <= slots) items.size else slots - 1
        Row(verticalAlignment = Alignment.CenterVertically) {
            items.take(shown).forEach { item ->
                TipIconButton(
                    icon = item.icon,
                    label = item.label,
                    onClick = item.onClick,
                    enabled = item.enabled,
                    selected = item.selected,
                    tint = item.tint,
                )
            }
            if (shown < items.size) OverflowMenu(items.drop(shown))
        }
    }
}

@Composable
fun OverflowMenu(items: List<ToolbarItem>) {
    var open by remember { mutableStateOf(false) }
    Box {
        TipIconButton(icon = Icons.Filled.MoreVert, label = stringResource(R.string.toolbar_more), onClick = { open = true })
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            items.forEach { item ->
                DropdownMenuItem(
                    text = { Text(item.label) },
                    leadingIcon = { Icon(item.icon, contentDescription = null) },
                    trailingIcon = { if (item.selected) Icon(Icons.Filled.Check, contentDescription = null) },
                    enabled = item.enabled,
                    onClick = {
                        open = false
                        item.onClick()
                    },
                )
            }
        }
    }
}
