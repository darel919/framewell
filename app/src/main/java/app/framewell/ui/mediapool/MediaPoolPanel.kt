package app.framewell.ui.mediapool

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.insertIntoTimeline
import app.framewell.engine.ProjectCommand
import app.framewell.model.Bin
import app.framewell.model.Media

private val MediaImportTypes = arrayOf("video/*", "audio/*", "image/*")

@Composable
fun MediaPoolPanel(
    editor: EditorViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
    modifier: Modifier = Modifier,
    onOpenMedia: () -> Unit = rememberImportAction(editor),
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val filter = remember { MediaFilter() }
    val dialogs = remember { MediaDialogs() }
    val selectedBin = state.view.bins.firstOrNull { it.id == filter.binId }
    val visible = remember(state.view.media, selectedBin, filter.query, filter.sort) {
        MediaQuery.visible(state.view.media, selectedBin, filter.query, filter.sort)
    }
    val callbacks = mediaCallbacks(editor, dialogs, onSelectMedia, rememberRelinkAction(editor))
    Column(modifier.fillMaxSize()) {
        MediaPoolToolbar(filter, state.busy, onOpenMedia)
        MediaBinRow(
            bins = state.view.bins,
            selected = selectedBin,
            onSelect = { filter.binId = it?.id },
            onNewBin = { dialogs.newBinSmart = it },
            onRenameBin = { dialogs.renamingBin = it },
            onMoveBin = { dialogs.movingBin = it },
            onDeleteBin = { removeBin(editor, filter, it) },
        )
        MediaCollection(
            media = visible,
            emptyText = stringResource(if (state.view.media.isEmpty()) R.string.media_empty_project else R.string.media_empty_filter),
            layout = filter.layout,
            bins = state.view.bins,
            selectedMediaId = selectedMediaId,
            callbacks = callbacks,
            modifier = Modifier.weight(1f),
        )
        MediaPoolDialogs(editor, dialogs)
        MoveBinDialogHost(editor, dialogs, state.view.bins)
    }
}

private fun removeBin(editor: EditorViewModel, filter: MediaFilter, bin: Bin) {
    editor.applyProject(ProjectCommand.RemoveBin(bin.id))
    filter.binId = null
}

@Composable
private fun rememberImportAction(editor: EditorViewModel): () -> Unit {
    val importer = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        if (uris.isNotEmpty()) editor.import(uris)
    }
    return { importer.launch(MediaImportTypes) }
}

@Composable
private fun rememberRelinkAction(editor: EditorViewModel): (Media) -> Unit {
    var relinkId by rememberSaveable { mutableStateOf<String?>(null) }
    val relinker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val target = relinkId
        if (uri != null && target != null) editor.relink(target, uri)
    }
    return { media ->
        relinkId = media.id
        relinker.launch(arrayOf("${media.kind.name}/*"))
    }
}

private fun mediaCallbacks(
    editor: EditorViewModel,
    dialogs: MediaDialogs,
    onSelectMedia: (String) -> Unit,
    relink: (Media) -> Unit,
): MediaCallbacks = MediaCallbacks(
    onSelect = { onSelectMedia(it.id) },
    onAdd = { editor.insertIntoTimeline(it.id) },
    onRelink = relink,
    onMove = { media, target -> editor.applyProject(ProjectCommand.UpdateMedia(media.copy(binId = target))) },
    onKeywords = { dialogs.keywordsFor = it },
    onRemove = { dialogs.removing = it },
)
