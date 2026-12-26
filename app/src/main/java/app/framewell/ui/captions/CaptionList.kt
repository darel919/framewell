package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.ui.time.formatUs

internal data class CaptionEntry(val clip: Clip)

@Composable
internal fun CaptionList(
    captions: List<CaptionEntry>,
    listState: CaptionListState,
    splittableIds: Set<String>,
    modifier: Modifier,
    onSelect: (CaptionEntry) -> Unit,
    onEdit: (CaptionEntry) -> Unit,
    onSplit: (CaptionEntry) -> Unit,
    onDelete: (CaptionEntry) -> Unit,
) {
    LazyColumn(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items(captions, key = { it.clip.id }) { entry ->
            val id = entry.clip.id
            CaptionRow(
                entry = entry,
                selecting = listState.selecting,
                checked = id in listState.selected,
                splittable = id in splittableIds,
                onClick = { if (listState.selecting) listState.toggle(id) else onSelect(entry) },
                onEdit = { onEdit(entry) },
                onSplit = { onSplit(entry) },
                onDelete = { onDelete(entry) },
            )
        }
    }
}

@Composable
private fun CaptionRow(
    entry: CaptionEntry,
    selecting: Boolean,
    checked: Boolean,
    splittable: Boolean,
    onClick: () -> Unit,
    onEdit: () -> Unit,
    onSplit: () -> Unit,
    onDelete: () -> Unit,
) {
    val emptyLabel = stringResource(R.string.caption_empty_text)
    val content = entry.clip.text?.content.orEmpty().ifBlank { emptyLabel }
    Card(onClick = onClick, modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            if (selecting) Checkbox(checked = checked, onCheckedChange = null, modifier = Modifier.padding(end = 8.dp))
            Column(Modifier.weight(1f)) {
                Text(
                    stringResource(R.string.caption_timing, formatUs(entry.clip.startUs), formatUs(entry.clip.endUs)),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(content, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            if (!selecting) CaptionMenu(onEdit = onEdit, splittable = splittable, onSplit = onSplit, onDelete = onDelete)
        }
    }
}
