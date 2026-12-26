package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Project
import app.framewell.model.TextStyle
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.snapToFrameUs

private const val DEFAULT_CAPTION_US = 2_000_000L

@Composable
fun CaptionsPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val defaultText = stringResource(R.string.caption_default_text)
    val listState = rememberCaptionListState()
    val edits = remember(editor, preview) { CaptionEdits(editor, preview) }
    val transfer: CaptionTransferViewModel = viewModel()
    val speech: SpeechCaptionViewModel = viewModel()
    val transferActions = rememberCaptionTransfer(editor, preview, transfer)
    val speechSource = remember(state) { speechSourceOf(state) }
    val captions = remember(state) { captionEntries(state) }
    val captionIds = remember(captions) { captions.map { it.clip.id }.toSet() }
    val selectedIds = remember(captionIds, listState.selected) { listState.selected.intersect(captionIds) }
    val visible = remember(captions, listState.query) { captions.filter { matchesCaptionQuery(it.clip, listState.query) } }
    val splittable = rememberSplittableIds(captions, preview, state.view.frameRate)
    Column(modifier.fillMaxSize().padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        CaptionsHeader(
            onAdd = { edits.addAtPlayhead(defaultText) },
            transfer = transferActions,
            listState = listState,
            hasCaptions = captions.isNotEmpty(),
            onShiftAll = { listState.shiftTargets = captionIds },
            onGenerate = speechSource?.let { source -> { speech.start(editor, source) } },
        )
        CaptionBars(listState, selectedIds)
        CaptionList(
            captions = visible,
            listState = listState,
            splittableIds = splittable,
            modifier = Modifier.weight(1f),
            onSelect = { editor.selectClip(it.clip.id) },
            onEdit = { listState.editing = it.clip },
            onSplit = { edits.splitAtPlayhead(it.clip.id) },
            onDelete = { edits.delete(it.clip.id) },
        )
    }
    CaptionDialogs(editor, edits, transfer, speech, listState, state.view)
}

@Composable
private fun CaptionsHeader(
    onAdd: () -> Unit,
    transfer: CaptionTransferActions,
    listState: CaptionListState,
    hasCaptions: Boolean,
    onShiftAll: () -> Unit,
    onGenerate: (() -> Unit)?,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.captions_title),
            modifier = Modifier.weight(1f),
            style = MaterialTheme.typography.titleMedium,
        )
        CaptionOptionsMenu(
            transfer = transfer,
            hasCaptions = hasCaptions,
            onSearch = listState::openSearch,
            onSelect = listState::startSelecting,
            onShiftAll = onShiftAll,
            onGenerate = onGenerate,
        )
        Button(onClick = onAdd) {
            Icon(Icons.Filled.Add, contentDescription = null)
            Text(stringResource(R.string.captions_add), modifier = Modifier.padding(start = 8.dp))
        }
    }
}

@Composable
private fun CaptionBars(listState: CaptionListState, selectedIds: Set<String>) {
    if (listState.searching) CaptionSearchField(listState)
    if (listState.selecting) {
        CaptionSelectionBar(
            count = selectedIds.size,
            onShift = { listState.shiftTargets = selectedIds },
            onDone = listState::stopSelecting,
        )
    }
}

@Composable
private fun CaptionDialogs(
    editor: EditorViewModel,
    edits: CaptionEdits,
    transfer: CaptionTransferViewModel,
    speech: SpeechCaptionViewModel,
    listState: CaptionListState,
    view: Project,
) {
    val review by transfer.review.collectAsStateWithLifecycle()
    val speechState by speech.state.collectAsStateWithLifecycle()
    SpeechCaptionDialog(speechState, onRetry = { speech.retry(editor) }, onDismiss = speech::dismiss)
    listState.editing?.let { current ->
        CaptionEditorDialog(
            initial = current,
            onSave = { clip ->
                edits.update(clip)
                listState.editing = null
            },
            onDismiss = { listState.editing = null },
        )
    }
    review?.let { CaptionImportFlow(it, transfer, editor) }
    listState.shiftTargets?.let { ids ->
        CaptionShiftDialog(
            view = view,
            clipIds = ids,
            onApply = { moves ->
                edits.shift(moves)
                listState.shiftTargets = null
            },
            onDismiss = { listState.shiftTargets = null },
        )
    }
}

@Composable
private fun rememberSplittableIds(captions: List<CaptionEntry>, preview: PreviewViewModel, frameRate: Float): Set<String> {
    val playhead = preview.positionUs.collectAsStateWithLifecycle()
    val splittable = remember(captions, frameRate) {
        derivedStateOf { splittableCaptionIds(captions.map { it.clip }, snapToFrameUs(playhead.value, frameRate)) }
    }
    return splittable.value
}

private fun captionEntries(state: EditorState): List<CaptionEntry> = captionClips(state.view).map(::CaptionEntry)

internal fun newCaption(startUs: Long, text: String, durationUs: Long = DEFAULT_CAPTION_US): Clip =
    Clip(kind = ClipKind.caption, startUs = startUs, durationUs = durationUs, text = TextStyle(content = text))
