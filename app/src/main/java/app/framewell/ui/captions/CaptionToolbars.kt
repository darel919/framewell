package app.framewell.ui.captions

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.ui.viewer.TipIconButton

@Composable
internal fun CaptionSearchField(listState: CaptionListState) {
    OutlinedTextField(
        value = listState.query,
        onValueChange = { listState.query = it },
        modifier = Modifier.fillMaxWidth(),
        singleLine = true,
        label = { Text(stringResource(R.string.captions_search_label)) },
        leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
        trailingIcon = {
            TipIconButton(
                icon = Icons.Filled.Close,
                label = stringResource(R.string.captions_search_close),
                onClick = listState::closeSearch,
            )
        },
    )
}

@Composable
internal fun CaptionSelectionBar(count: Int, onShift: () -> Unit, onDone: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(stringResource(R.string.captions_selected, count), modifier = Modifier.weight(1f))
        TextButton(onClick = onShift, enabled = count > 0) {
            Text(stringResource(R.string.captions_shift_selected_action))
        }
        TextButton(onClick = onDone) {
            Text(stringResource(R.string.captions_select_done))
        }
    }
}
