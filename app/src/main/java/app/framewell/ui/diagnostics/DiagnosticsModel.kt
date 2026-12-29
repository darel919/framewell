package app.framewell.ui.diagnostics

import android.content.Context
import android.media.MediaFormat
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.diagnostics.Diagnostics
import app.framewell.diagnostics.LastExit
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.export.EncoderCatalog
import app.framewell.export.putEncoders
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class DiagnosticsModel(
    private val appContext: Context,
    private val editor: EditorViewModel,
    private val scope: CoroutineScope,
) {
    private val diagnostics: Diagnostics = (appContext as FramewellApp).diagnostics
    var lastExit: LastExit? by mutableStateOf(null)
        private set

    var resources: ResourceReport? by mutableStateOf(null)
        private set

    var goldenReport: String? by mutableStateOf(null)
        private set
    var goldenRunning by mutableStateOf(false)
        private set

    fun runGolden() {
        if (goldenRunning) return
        goldenRunning = true
        scope.launchReporting(appContext, editor, R.string.diagnostics_golden_failed) {
            try {
                goldenReport = withContext(Dispatchers.IO) {
                    val mime = MediaFormat.MIMETYPE_VIDEO_AVC
                    askCore("render", "goldenReport") {
                        put("tempDir", appContext.cacheDir.path)
                        putEncoders(EncoderCatalog.hardwareEncodersFor(mime), mime)
                    }.jsonPrimitive.content
                }
            } finally {
                goldenRunning = false
            }
        }
    }

    fun load() {
        scope.launchReporting(appContext, editor, R.string.diagnostics_load_failed) {
            lastExit = withContext(Dispatchers.IO) { diagnostics.lastExit() }
            resources = withContext(Dispatchers.IO) { resourceReport() }
        }
    }

    private fun resourceReport(): ResourceReport = CoreJson.format.decodeFromJsonElement(
        ResourceReport.serializer(),
        askCore("diagnostics", "resourceReport") {},
    )

    fun export(destination: Uri) {
        scope.launchReporting(appContext, editor, R.string.diagnostics_export_failed) {
            withContext(Dispatchers.IO) { diagnostics.exportTo(destination) }
            editor.post(UserMessage.Toast(appContext.getString(R.string.diagnostics_exported)))
        }
    }

    fun clear() {
        scope.launchReporting(appContext, editor, R.string.diagnostics_clear_failed) {
            withContext(Dispatchers.IO) { diagnostics.clear() }
            lastExit = null
            editor.post(UserMessage.Toast(appContext.getString(R.string.diagnostics_cleared)))
        }
    }
}
