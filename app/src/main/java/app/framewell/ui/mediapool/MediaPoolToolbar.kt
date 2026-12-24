package app.framewell.ui.mediapool

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.FileDownload
import androidx.compose.material.icons.filled.GridView
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Sort
import androidx.compose.material.icons.filled.ViewList
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ui.controls.IconActionButton

@Composable
fun MediaPoolToolbar(filter: MediaFilter, busy: Boolean, onImport: () -> Unit) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            FilledTonalButton(onClick = onImport) {
                Icon(Icons.Filled.FileDownload, contentDescription = null, modifier = Modifier.size(ButtonDefaults.IconSize))
                Spacer(Modifier.width(ButtonDefaults.IconSpacing))
                Text(stringResource(R.string.media_import))
            }
            Spacer(Modifier.weight(1f))
            SortMenu(filter)
            LayoutToggle(filter)
        }
        OutlinedTextField(
            value = filter.query,
            onValueChange = { filter.query = it },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
            label = { Text(stringResource(R.string.media_search_label)) },
            leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
        )
        if (busy) LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
    }
}

@Composable
private fun SortMenu(filter: MediaFilter) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconActionButton(
            icon = Icons.Filled.Sort,
            name = stringResource(R.string.media_sort_action_name),
            detail = stringResource(R.string.media_sort_action_detail),
            onClick = { open = true },
        )
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            MediaSort.entries.forEach { option ->
                DropdownMenuItem(
                    text = { Text(stringResource(option.labelRes)) },
                    trailingIcon = {
                        if (option == filter.sort) Icon(Icons.Filled.Check, contentDescription = null)
                    },
                    onClick = {
                        open = false
                        filter.sort = option
                    },
                )
            }
        }
    }
}

@Composable
private fun LayoutToggle(filter: MediaFilter) {
    val showingTiles = filter.layout == MediaLayout.Tiles
    IconActionButton(
        icon = if (showingTiles) Icons.Filled.ViewList else Icons.Filled.GridView,
        name = stringResource(if (showingTiles) R.string.media_list_view_name else R.string.media_tile_view_name),
        detail = stringResource(if (showingTiles) R.string.media_list_view_detail else R.string.media_tile_view_detail),
        onClick = { filter.layout = if (showingTiles) MediaLayout.List else MediaLayout.Tiles },
    )
}
