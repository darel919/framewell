package app.framewell.ui.captions

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import app.framewell.editor.EditorViewModel
import app.framewell.engine.SidecarFormat
import app.framewell.ui.documents.SaveDocument
import app.framewell.ui.documents.SaveRequest
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.snapToFrameUs

private const val SRT_MIME = "application/x-subrip"
private const val VTT_MIME = "text/vtt"
private val IMPORT_MIME_TYPES = arrayOf("text/*", SRT_MIME, "application/ttml+xml", "application/xml", "application/octet-stream")
private val UNSAFE_FILE_CHARS = Regex("[\\\\/:*?\"<>|]")

class CaptionTransferActions(
    val startImport: () -> Unit,
    val exportSrt: () -> Unit,
    val exportVtt: () -> Unit,
)

@Composable
fun rememberCaptionTransfer(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    transfer: CaptionTransferViewModel,
): CaptionTransferActions {
    val importer = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let {
            val playheadUs = snapToFrameUs(preview.positionUs.value, editor.state.value.view.frameRate)
            transfer.importFrom(editor, it, playheadUs)
        }
    }
    val saveSrt = rememberLauncherForActivityResult(SaveDocument()) { uri ->
        uri?.let { transfer.export(editor, it, SidecarFormat.srt) }
    }
    val saveVtt = rememberLauncherForActivityResult(SaveDocument()) { uri ->
        uri?.let { transfer.export(editor, it, SidecarFormat.webVtt) }
    }
    return CaptionTransferActions(
        startImport = { importer.launch(IMPORT_MIME_TYPES) },
        exportSrt = { saveSrt.launch(SaveRequest(fileNameFor(editor, "srt"), SRT_MIME)) },
        exportVtt = { saveVtt.launch(SaveRequest(fileNameFor(editor, "vtt"), VTT_MIME)) },
    )
}

private fun fileNameFor(editor: EditorViewModel, extension: String): String {
    val base = editor.state.value.view.sequenceName.replace(UNSAFE_FILE_CHARS, "_").trim()
    return "${base.ifEmpty { "captions" }}.$extension"
}
