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
fun CaptionTransferMenu(actions: CaptionTransferActions) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TipIconButton(
            icon = Icons.Filled.MoreVert,
            label = stringResource(R.string.captions_transfer_options),
            onClick = { expanded = true },
        )
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.captions_import_menu)) },
                onClick = {
                    expanded = false
                    actions.startImport()
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.captions_export_srt_menu)) },
                onClick = {
                    expanded = false
                    actions.exportSrt()
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.captions_export_vtt_menu)) },
                onClick = {
                    expanded = false
                    actions.exportVtt()
                },
            )
        }
    }
}
