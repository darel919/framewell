package app.framewell.ui.mediapool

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
import app.framewell.model.Bin
import app.framewell.model.Media
import app.framewell.ui.controls.IconActionButton

@Composable
fun MediaItemMenu(media: Media, bins: List<Bin>, callbacks: MediaCallbacks) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        IconActionButton(
            icon = Icons.Filled.MoreVert,
            name = stringResource(R.string.media_more_name),
            detail = stringResource(R.string.media_more_detail),
            onClick = { expanded = true },
        )
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.media_add_name)) },
                onClick = {
                    expanded = false
                    callbacks.onAdd(media)
                },
            )
            if (media.binId != null) {
                DropdownMenuItem(
                    text = { Text(stringResource(R.string.media_remove_from_bin)) },
                    onClick = {
                        expanded = false
                        callbacks.onMove(media, null)
                    },
                )
            }
            MoveToBinItems(bins.filter { it.smartQuery == null && it.id != media.binId }) { binId ->
                expanded = false
                callbacks.onMove(media, binId)
            }
            DropdownMenuItem(
                text = { Text(stringResource(R.string.media_edit_keywords)) },
                onClick = {
                    expanded = false
                    callbacks.onKeywords(media)
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.media_remove)) },
                onClick = {
                    expanded = false
                    callbacks.onRemove(media)
                },
            )
        }
    }
}

@Composable
private fun MoveToBinItems(bins: List<Bin>, onMove: (String) -> Unit) {
    bins.forEach { bin ->
        DropdownMenuItem(
            text = { Text(stringResource(R.string.media_move_to, bin.name)) },
            onClick = { onMove(bin.id) },
        )
    }
}
