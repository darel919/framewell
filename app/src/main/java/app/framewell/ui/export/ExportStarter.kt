package app.framewell.ui.export

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.media.MediaFormat
import android.net.Uri
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.export.ExportPreset
import app.framewell.export.ExportPresets
import app.framewell.export.ExportRefused
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import app.framewell.export.ExportStatus
import app.framewell.export.QueueRequest
import app.framewell.model.Rate
import app.framewell.ui.documents.SaveDocument
import app.framewell.ui.documents.SaveRequest
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

data class ExportStarter(
    val presets: List<ExportPreset>?,
    val defaultPreset: ExportPreset?,
    val start: (ExportRequest) -> Unit,
    val queue: (ExportRequest.Render, Boolean) -> Unit,
)

@Composable
fun rememberExportStarter(editor: EditorViewModel, projectDir: File, projectName: String): ExportStarter {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val state by editor.state.collectAsStateWithLifecycle()
    val sequence = state.view
    val presets by produceState<List<ExportPreset>?>(initialValue = null, sequence.width, sequence.height) {
        value = withContext(Dispatchers.Default) { ExportPresets.available(sequence) }
    }
    var pending by remember { mutableStateOf<ExportRequest?>(null) }
    val busyTitle = stringResource(R.string.export_busy_title)
    val busyDetail = stringResource(R.string.export_busy_detail)
    val saveLauncher = rememberLauncherForActivityResult(SaveDocument()) { uri ->
        val request = pending
        pending = null
        if (uri != null && request != null) dispatch(context, editor, projectDir, request, uri, scope)
    }
    val folderLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { folder ->
        val request = pending
        pending = null
        if (folder != null && request != null) dispatch(context, editor, projectDir, request, folder, scope)
    }
    val route: (ExportRequest) -> Unit = { request ->
        when {
            request.opensGallery() || request is ExportRequest.Images -> dispatch(context, editor, projectDir, request, null, scope)
            request is ExportRequest.Render -> {
                pending = request
                folderLauncher.launch(null)
            }
            else -> {
                pending = request
                saveLauncher.launch(SaveRequest(request.documentName(projectName), request.mimeType()))
            }
        }
    }
    val permissionLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        val request = pending
        pending = null
        request?.let(route)
    }
    val start: (ExportRequest) -> Unit = { request ->
        if (request !is ExportRequest.Timeline && isRenderBusy()) {
            editor.post(UserMessage.Blocker(busyTitle, busyDetail))
        } else if (needsNotificationPermission(context)) {
            pending = request
            permissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            route(request)
        }
    }
    val queue: (ExportRequest.Render, Boolean) -> Unit = { request, stems ->
        scope.launch { enqueueRequest(context, editor, projectDir, projectName, request, stems) }
    }
    return ExportStarter(
        presets = presets,
        defaultPreset = presets.orEmpty().defaultPreset(),
        start = start,
        queue = queue,
    )
}

private suspend fun enqueueRequest(
    context: Context,
    editor: EditorViewModel,
    projectDir: File,
    projectName: String,
    request: ExportRequest.Render,
    stems: Boolean,
) {
    val title = context.getString(R.string.export_queue_title)
    try {
        val sequenceId = editor.state.value.view.sequenceId
        val added = withContext(Dispatchers.IO) {
            ExportService.enqueue(
                context,
                projectDir,
                QueueRequest(
                    sequenceId = sequenceId,
                    projectName = projectName,
                    preset = request.preset.copy(videoBitrate = request.videoBitrate),
                    audioOnly = request.audioOnly || stems,
                    range = request.range,
                    stems = stems,
                ),
            )
        }
        if (added == 0) editor.post(UserMessage.Blocker(title, context.getString(R.string.export_queue_stems_none)))
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (refused: ExportRefused) {
        editor.post(UserMessage.Blocker(title, context.getString(R.string.export_queue_refused)))
    } catch (failure: Exception) {
        editor.post(UserMessage.Blocker(title, failure.message ?: context.getString(R.string.export_queue_unreadable)))
    }
}

private fun List<ExportPreset>.defaultPreset(): ExportPreset? =
    firstOrNull { it.isDefault() } ?: firstOrNull()

private fun ExportPreset.isDefault(): Boolean =
    !hdr &&
        delivery == null &&
        videoMime == MediaFormat.MIMETYPE_VIDEO_AVC &&
        shortEdge == DEFAULT_SHORT_EDGE &&
        frameRate == Rate.whole(DEFAULT_FPS)

private fun isRenderBusy(): Boolean {
    val state = ExportService.state.value
    return ExportStatus.busy || state is ExportState.Running || state is ExportState.Paused || state is ExportState.Blocked
}

private fun needsNotificationPermission(context: Context): Boolean =
    Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
        context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED

private fun dispatch(
    context: Context,
    editor: EditorViewModel,
    projectDir: File,
    request: ExportRequest,
    destination: Uri?,
    scope: CoroutineScope,
) {
    when (request) {
        is ExportRequest.Render -> ExportService.start(
            context,
            projectDir,
            editor.state.value.view.sequenceId,
            request.preset,
            destination,
            request.audioOnly,
            request.videoBitrate,
            request.range,
        )
        is ExportRequest.Images -> scope.launch {
            try {
                ExportService.startImages(
                    context,
                    projectDir,
                    editor.state.value.view.sequenceId,
                    request.folder,
                    request.depth,
                    request.range,
                )
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                editor.post(
                    UserMessage.Blocker(
                        context.getString(R.string.export_image_title),
                        failure.message ?: context.getString(R.string.export_snapshot_failed),
                    ),
                )
            }
        }
        is ExportRequest.Timeline -> editor.exportInterchange(request.format, requireNotNull(destination))
    }
}

private const val DEFAULT_SHORT_EDGE = 1080
private const val DEFAULT_FPS = 30
