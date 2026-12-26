package app.framewell.ui.export

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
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
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.feedback.openExternal
import app.framewell.ui.viewer.ViewerInput
import app.framewell.ui.viewer.rememberViewerStatus

@Composable
fun ExportScreen(
    editor: EditorViewModel,
    starter: ExportStarter,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val exportState by ExportService.state.collectAsStateWithLifecycle()
    val editorState by editor.state.collectAsStateWithLifecycle()
    val timeline = editorState.view
    val status = rememberViewerStatus(timeline, ViewerInput())
    val settingsState = rememberExportSettings(starter, timeline)
    val proofPreview = settingsState.selected?.takeIf { preset ->
        preset.hdr && !settingsState.audioOnly && timeline.hasSdrMaster()
    }?.let { R.string.export_proof_preview_pq }
    val selection = editorState.selectedClip?.let { clip -> ExportRange(clip.startUs, clip.endUs) }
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
                        aspectRatio = timeline.width.toFloat() / timeline.height,
                        proofDescriptionRes = proofPreview,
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
                    ExportSettingsList(starter, settingsState, timeline, selection, settingsModifier)
                },
                modifier = Modifier.weight(1f),
            )
        }
    }
}

private fun Project.hasSdrMaster(): Boolean {
    val policy = activeSequence.colourPolicy
    val master = when {
        policy.legacy -> null
        policy.intent == ColourIntent.automatic -> policy.automaticMaster
        else -> policy.intent
    }
    return master == ColourIntent.rec709
}
