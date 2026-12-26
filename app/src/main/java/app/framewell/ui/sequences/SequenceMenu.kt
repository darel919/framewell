package app.framewell.ui.sequences

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Speed
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R

enum class SequenceAction { Create, Duplicate, Rename, ChangeRate, Master, Delete }

private val CheckSlot = 24.dp

@Composable
fun SequenceMenu(
    expanded: Boolean,
    entries: List<SequenceEntry>,
    onDismiss: () -> Unit,
    onSwitch: (String) -> Unit,
    onAction: (SequenceAction) -> Unit,
) {
    DropdownMenu(expanded = expanded, onDismissRequest = onDismiss) {
        entries.forEach { entry ->
            DropdownMenuItem(
                text = { Text(entry.name, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                leadingIcon = { ActiveMark(entry.active) },
                onClick = {
                    onDismiss()
                    onSwitch(entry.id)
                },
            )
        }
        HorizontalDivider()
        ActionItem(Icons.Filled.Add, R.string.sequence_new) { onDismiss(); onAction(SequenceAction.Create) }
        ActionItem(Icons.Filled.ContentCopy, R.string.sequence_duplicate) { onDismiss(); onAction(SequenceAction.Duplicate) }
        ActionItem(Icons.Filled.Edit, R.string.sequence_rename) { onDismiss(); onAction(SequenceAction.Rename) }
        ActionItem(Icons.Filled.Speed, R.string.sequence_change_rate) { onDismiss(); onAction(SequenceAction.ChangeRate) }
        ActionItem(Icons.Filled.Tune, R.string.colour_sequence_settings) { onDismiss(); onAction(SequenceAction.Master) }
        if (entries.size > 1) {
            ActionItem(Icons.Filled.Delete, R.string.sequence_delete) { onDismiss(); onAction(SequenceAction.Delete) }
        }
    }
}

@Composable
private fun ActiveMark(active: Boolean) {
    if (active) {
        Icon(Icons.Filled.Check, contentDescription = stringResource(R.string.sequence_active))
    } else {
        Spacer(Modifier.size(CheckSlot))
    }
}

@Composable
private fun ActionItem(icon: ImageVector, @StringRes label: Int, onClick: () -> Unit) {
    DropdownMenuItem(
        text = { Text(stringResource(label)) },
        leadingIcon = { Icon(icon, contentDescription = null) },
        onClick = onClick,
    )
}
