package app.framewell.ui.captions

import androidx.compose.foundation.layout.Box
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.ui.viewer.TipIconButton

@Composable
fun CaptionMenu(onEdit: () -> Unit, splittable: Boolean, onSplit: () -> Unit, onDelete: () -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TipIconButton(
            icon = Icons.Filled.MoreVert,
            label = stringResource(R.string.caption_options),
            onClick = { expanded = true },
        )
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.caption_edit)) },
                onClick = {
                    expanded = false
                    onEdit()
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.caption_split_action)) },
                enabled = splittable,
                onClick = {
                    expanded = false
                    onSplit()
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.caption_delete_name)) },
                onClick = {
                    expanded = false
                    onDelete()
                },
            )
        }
    }
}
