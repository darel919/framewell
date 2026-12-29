package app.framewell.ui.timeline

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R

@Composable
internal fun AttributePasteHost(ts: TimelineState, actions: TimelineActions) {
    val source = ts.attributeClipboard
    if (!ts.attributeChooserOpen || source == null) return
    AttributePasteDialog(
        groups = remember(source) { attributeGroupsFor(source.clip) },
        onConfirm = actions::pasteAttributes,
        onDismiss = { ts.attributeChooserOpen = false },
    )
}

@Composable
private fun AttributePasteDialog(
    groups: List<AttributeGroup>,
    onConfirm: (Set<AttributeGroup>) -> Unit,
    onDismiss: () -> Unit,
) {
    var selected by remember { mutableStateOf(groups.filter { it.checkedByDefault }.toSet()) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.timeline_paste_attributes)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                groups.forEach { group ->
                    AttributeRow(
                        label = stringResource(group.labelRes),
                        checked = group in selected,
                        onToggle = { on -> selected = if (on) selected + group else selected - group },
                    )
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onConfirm(selected) }, enabled = selected.isNotEmpty()) {
                Text(stringResource(R.string.timeline_attributes_confirm))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun AttributeRow(label: String, checked: Boolean, onToggle: (Boolean) -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .toggleable(value = checked, role = Role.Checkbox, onValueChange = onToggle),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Checkbox(checked = checked, onCheckedChange = null)
        Text(label, Modifier.padding(start = 8.dp))
    }
}
