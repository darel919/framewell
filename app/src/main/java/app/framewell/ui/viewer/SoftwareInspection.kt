package app.framewell.ui.viewer

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.playback.PreviewFiles
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal sealed interface InspectionPicture {
    data object Loading : InspectionPicture
    data object Unavailable : InspectionPicture
    data class Ready(val bitmap: Bitmap) : InspectionPicture
}

@Composable
internal fun rememberSoftwareInspection(
    project: Project,
    timeUs: Long,
    proofTransfer: String = "pq",
    diagnostic: ViewerDiagnostic? = null,
): InspectionPicture {
    val context = LocalContext.current.applicationContext
    val result = remember(project, timeUs, proofTransfer, diagnostic) { mutableStateOf<InspectionPicture>(InspectionPicture.Loading) }
    LaunchedEffect(context, project, timeUs, proofTransfer, diagnostic) {
        delay(120)
        result.value = try {
            val bitmap = withContext(Dispatchers.IO) {
                inspectionLock.withLock { inspectSoftware(context, project, timeUs, proofTransfer, diagnostic) }
            }
            InspectionPicture.Ready(bitmap)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            InspectionPicture.Unavailable
        }
    }
    return result.value
}

private val inspectionLock = Mutex()

private fun inspectSoftware(
    context: Context,
    project: Project,
    timeUs: Long,
    proofTransfer: String,
    diagnostic: ViewerDiagnostic?,
): Bitmap = PreviewFiles(context).use { files ->
    val request = buildJsonObject {
        put("kind", if (diagnostic == null) "pqProof" else "overlay")
        diagnostic?.let { put("overlay", it.wire) }
    }
    val sources = NativeCore.openSources()
    val projectJson = CoreJson.format.encodeToString(Project.serializer(), project)
    val result = try {
        if (diagnostic == null && proofTransfer == "hlg") {
            NativeCore.masterComparisonFrame(
                projectJson,
                timeUs,
                hlgProofRequest(),
                sources,
                files,
            )
        } else {
            NativeCore.inspectSoftwareFrame(
                projectJson,
                timeUs,
                request.toString(),
                sources,
                files,
            )
        }
    } finally {
        NativeCore.closeSources(sources)
    }
    val header = if (diagnostic == null && proofTransfer == "hlg") 6 else 2
    val width = result[0]
    val height = result[1]
    Bitmap.createBitmap(result, header, width, width, height, Bitmap.Config.ARGB_8888)
}

private fun hlgProofRequest(): String = buildJsonObject {
    put("intent", ColourIntent.hlg.name)
    put("mode", "wipe")
    put("divider", 0f)
}.toString()
