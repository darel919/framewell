package app.framewell.ui.export

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.export.ExportRange
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.feedback.openExternal
import app.framewell.ui.viewer.DisplayFacts
import app.framewell.ui.viewer.SequenceMaster
import app.framewell.ui.viewer.ViewerInput
import app.framewell.ui.viewer.proxyWarningAt
import app.framewell.ui.viewer.rememberSoftwareInspection
import app.framewell.ui.viewer.rememberViewerStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun ExportScreen(
    editor: EditorViewModel,
    starter: ExportStarter,
    onClose: () -> Unit,
    display: DisplayFacts,
    modifier: Modifier = Modifier,
    playheadUs: Long = 0L,
) {
    val context = LocalContext.current
    val exportState by ExportService.state.collectAsStateWithLifecycle()
    val editorState by editor.state.collectAsStateWithLifecycle()
    val timeline = editorState.view
    val exportDisplay = display.copy(surfaceHdr = false)
    val status = rememberViewerStatus(timeline, ViewerInput(display = exportDisplay))
    val settingsState = rememberExportSettings(starter, timeline)
    val proofTransfer = if (settingsState.selected?.hdr == true) settingsState.deliveryTransfer else "sdr"
    val masterTransfer = when (status.master) {
        SequenceMaster.Sdr -> "sdr"
        SequenceMaster.Pq -> "pq"
        SequenceMaster.Hlg -> "hlg"
        SequenceMaster.Unresolved -> null
    }
    val proofTime = if (
        !settingsState.images && settingsState.canStart && !settingsState.audioOnly &&
        masterTransfer != null && proofTransfer != masterTransfer && !timeline.activeSequence.colourPolicy.legacy &&
        exportState !is ExportState.Running && (exportState as? ExportState.Paused)?.held != true
    ) {
        settingsState.span?.startUs ?: playheadUs.coerceIn(0L, (timeline.durationUs - 1L).coerceAtLeast(0L))
    } else {
        null
    }
    val selection = editorState.selectedClip?.let { clip -> ExportRange(clip.startUs, clip.endUs) }
    val queueActions = rememberQueueActions(editor)
    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) { ExportService.refreshQueue(context) }
    }
    Surface(modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            TopAppBar(
                title = { Text(stringResource(R.string.export_title)) },
                navigationIcon = {
                    IconActionButton(
                        icon = Icons.AutoMirrored.Filled.ArrowBack,
                        name = stringResource(R.string.export_back_name),
                        detail = stringResource(R.string.export_back_detail),
                        onClick = onClose,
                    )
                },
            )
            ExportLayout(
                preview = { previewModifier ->
                    ExportPreviewPane(
                        state = exportState,
                        status = status,
                        proxyWarning = proxyWarningAt(editorState.proxyWarnings.spans, playheadUs),
                        aspectRatio = timeline.width.toFloat() / timeline.height,
                        proof = proofTime?.let { rememberSoftwareInspection(timeline, it, proofTransfer) },
                        proofTimeUs = proofTime,
                        proofTransfer = proofTransfer,
                        modifier = previewModifier,
                    )
                },
                status = {
                    ExportStatusPanel(
                        state = exportState,
                        onCancel = { ExportService.cancel(context) },
                        onOpen = { uri -> openExternal(context, editor, viewIntent(context, uri)) },
                        onShare = { uri -> openExternal(context, editor, shareIntent(context, uri)) },
                    )
                },
                settings = { settingsModifier ->
                    ExportSettingsList(starter, settingsState, timeline, selection, queueActions, settingsModifier)
                },
                modifier = Modifier.weight(1f),
            )
        }
    }
}
