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
    val headline: String? = null,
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
        val imageSequence: Boolean = false,
    ) : ExportState

    data class Paused(
        val reason: String,
        val failure: ExportFailure? = null,
        val held: Boolean = false,
        val imageSequence: Boolean = false,
    ) : ExportState

    data class Blocked(val missing: List<String>) : ExportState

    data class Failed(val message: String) : ExportState

    data class Done(val uri: Uri, val frameCount: Long? = null, val warning: String? = null) : ExportState
}
