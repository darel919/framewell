package app.framewell.ui.mediapool

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.DriveFileMove
import androidx.compose.material.icons.filled.CreateNewFolder
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.SavedSearch
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Bin
import app.framewell.ui.controls.IconActionButton

@Composable
fun MediaBinRow(
    bins: List<Bin>,
    selected: Bin?,
    onSelect: (Bin?) -> Unit,
    onNewBin: (Boolean) -> Unit,
    onRenameBin: (Bin) -> Unit,
    onMoveBin: (Bin) -> Unit,
    onDeleteBin: (Bin) -> Unit,
    modifier: Modifier = Modifier,
) {
    FlowRow(
        modifier = modifier.fillMaxWidth().padding(horizontal = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        FilterChip(
            selected = selected == null,
            onClick = { onSelect(null) },
            label = { Text(stringResource(R.string.bin_all)) },
        )
        bins.forEach { bin ->
            BinChip(bin, selected = selected?.id == bin.id, onSelect = { onSelect(bin) })
        }
        BinActions(selected, onNewBin, onRenameBin, onMoveBin, onDeleteBin)
    }
}

@Composable
private fun BinActions(
    selected: Bin?,
    onNewBin: (Boolean) -> Unit,
    onRenameBin: (Bin) -> Unit,
    onMoveBin: (Bin) -> Unit,
    onDeleteBin: (Bin) -> Unit,
) {
    IconActionButton(
        icon = Icons.Filled.CreateNewFolder,
        name = stringResource(R.string.bin_new_name),
        detail = stringResource(R.string.bin_new_detail),
        onClick = { onNewBin(false) },
    )
    IconActionButton(
        icon = Icons.Filled.SavedSearch,
        name = stringResource(R.string.bin_new_smart_name),
        detail = stringResource(R.string.bin_new_smart_detail),
        onClick = { onNewBin(true) },
    )
    selected?.let { bin ->
        IconActionButton(
            icon = Icons.Filled.Edit,
            name = stringResource(R.string.bin_rename_name),
            detail = stringResource(R.string.bin_rename_detail),
            onClick = { onRenameBin(bin) },
        )
        IconActionButton(
            icon = Icons.AutoMirrored.Filled.DriveFileMove,
            name = stringResource(R.string.bin_move_name),
            detail = stringResource(R.string.bin_move_detail),
            onClick = { onMoveBin(bin) },
        )
        IconActionButton(
            icon = Icons.Filled.Delete,
            name = stringResource(R.string.bin_delete_name),
            detail = stringResource(R.string.bin_delete_detail),
            onClick = { onDeleteBin(bin) },
        )
    }
}

@Composable
private fun BinChip(bin: Bin, selected: Boolean, onSelect: () -> Unit) {
    FilterChip(
        selected = selected,
        onClick = onSelect,
        label = { Text(bin.name, maxLines = 1) },
        leadingIcon = {
            Icon(
                imageVector = if (bin.smartQuery != null) Icons.Filled.SavedSearch else Icons.Filled.Folder,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
        },
    )
}
