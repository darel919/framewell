package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.TextStyle
import app.framewell.ui.time.formatUs
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.snapToFrameUs

private const val DEFAULT_CAPTION_US = 2_000_000L

private data class CaptionEntry(val clip: Clip)

@Composable
fun CaptionsPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val captions = remember(state) { captionEntries(state) }
    val defaultText = stringResource(R.string.caption_default_text)
    val transfer: CaptionTransferViewModel = viewModel()
    val review by transfer.review.collectAsStateWithLifecycle()
    val transferActions = rememberCaptionTransfer(editor, preview, transfer)
    var draft by remember { mutableStateOf<Clip?>(null) }
    Column(modifier.fillMaxSize().padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        CaptionsHeader(
            onAdd = {
                editor.insertOverlay(newCaption(snapToFrameUs(preview.positionUs.value, state.view.frameRate), defaultText))
            },
            transfer = transferActions,
        )
        CaptionList(
            captions = captions,
            modifier = Modifier.weight(1f),
            onSelect = { editor.selectClip(it.clip.id) },
            onEdit = { draft = it.clip },
            onDelete = { editor.apply(Command.RemoveClip(it.clip.id, ripple = false)) },
        )
    }
    draft?.let { current ->
        CaptionEditorDialog(
            initial = current,
            onSave = { clip ->
                editor.apply(Command.UpdateClip(clip))
                draft = null
            },
            onDismiss = { draft = null },
        )
    }
    review?.let { CaptionImportFlow(it, transfer, editor) }
}

@Composable
private fun CaptionsHeader(onAdd: () -> Unit, transfer: CaptionTransferActions) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.captions_title),
            modifier = Modifier.weight(1f),
            style = MaterialTheme.typography.titleMedium,
        )
        CaptionTransferMenu(transfer)
        Button(onClick = onAdd) {
            Icon(Icons.Filled.Add, contentDescription = null)
            Text(stringResource(R.string.captions_add), modifier = Modifier.padding(start = 8.dp))
        }
    }
}

@Composable
private fun CaptionList(
    captions: List<CaptionEntry>,
    modifier: Modifier,
    onSelect: (CaptionEntry) -> Unit,
    onEdit: (CaptionEntry) -> Unit,
    onDelete: (CaptionEntry) -> Unit,
) {
    LazyColumn(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items(captions, key = { it.clip.id }) { entry ->
            CaptionRow(
                entry = entry,
                onSelect = { onSelect(entry) },
                onEdit = { onEdit(entry) },
                onDelete = { onDelete(entry) },
            )
        }
    }
}

@Composable
private fun CaptionRow(entry: CaptionEntry, onSelect: () -> Unit, onEdit: () -> Unit, onDelete: () -> Unit) {
    val emptyLabel = stringResource(R.string.caption_empty_text)
    val content = entry.clip.text?.content.orEmpty().ifBlank { emptyLabel }
    Card(onClick = onSelect, modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(
                    stringResource(R.string.caption_timing, formatUs(entry.clip.startUs), formatUs(entry.clip.endUs)),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(content, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            CaptionMenu(onEdit = onEdit, onDelete = onDelete)
        }
    }
}

private fun captionEntries(state: EditorState): List<CaptionEntry> = captionClips(state.view).map(::CaptionEntry)

internal fun newCaption(startUs: Long, text: String, durationUs: Long = DEFAULT_CAPTION_US): Clip =
    Clip(kind = ClipKind.caption, startUs = startUs, durationUs = durationUs, text = TextStyle(content = text))
