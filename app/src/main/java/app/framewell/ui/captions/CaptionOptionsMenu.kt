package app.framewell.ui.captions

import androidx.annotation.StringRes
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
fun CaptionOptionsMenu(
    transfer: CaptionTransferActions,
    hasCaptions: Boolean,
    onSearch: () -> Unit,
    onSelect: () -> Unit,
    onShiftAll: () -> Unit,
    onGenerate: (() -> Unit)?,
) {
    var expanded by remember { mutableStateOf(false) }
    val close = { expanded = false }
    Box {
        TipIconButton(
            icon = Icons.Filled.MoreVert,
            label = stringResource(R.string.captions_tools_options),
            onClick = { expanded = true },
        )
        DropdownMenu(expanded = expanded, onDismissRequest = close) {
            OptionsItem(R.string.captions_search_action, enabled = hasCaptions) { close(); onSearch() }
            OptionsItem(R.string.captions_select_action, enabled = hasCaptions) { close(); onSelect() }
            OptionsItem(R.string.captions_shift_all_menu, enabled = hasCaptions) { close(); onShiftAll() }
            OptionsItem(R.string.captions_speech_menu, enabled = onGenerate != null) { close(); onGenerate?.invoke() }
            OptionsItem(R.string.captions_import_menu) { close(); transfer.startImport() }
            OptionsItem(R.string.captions_export_srt_menu) { close(); transfer.exportSrt() }
            OptionsItem(R.string.captions_export_vtt_menu) { close(); transfer.exportVtt() }
        }
    }
}

@Composable
private fun OptionsItem(@StringRes label: Int, enabled: Boolean = true, onClick: () -> Unit) {
    DropdownMenuItem(text = { Text(stringResource(label)) }, enabled = enabled, onClick = onClick)
}
