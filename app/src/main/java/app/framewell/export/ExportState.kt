package app.framewell.export

import android.net.Uri
import app.framewell.model.Renderer
import kotlinx.serialization.Serializable

@Serializable
data class ExportFailure(
    val renderer: Renderer,
    val title: String,
    val detail: String,
    val offersSwitch: Boolean,
)

sealed interface ExportState {
    data object Idle : ExportState

    data class Running(
        val progress: Float,
        val etaSeconds: Long?,
        val note: String?,
        val playheadUs: Long,
        val durationUs: Long,
        val previewAvailable: Boolean = true,
    ) : ExportState

    data class Paused(val reason: String, val failure: ExportFailure? = null, val held: Boolean = false) : ExportState

    data class Blocked(val missing: List<String>) : ExportState

    data class Failed(val message: String) : ExportState

    data class Done(val uri: Uri) : ExportState
}
