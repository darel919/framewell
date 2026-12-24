package app.framewell.export

import android.net.Uri

sealed interface ExportState {
    data object Idle : ExportState

    data class Running(
        val progress: Float,
        val etaSeconds: Long?,
        val note: String?,
        val playheadUs: Long,
        val durationUs: Long,
    ) : ExportState

    data class Paused(val reason: String) : ExportState

    data class Blocked(val missing: List<String>) : ExportState

    data class Failed(val message: String) : ExportState

    data class Done(val uri: Uri) : ExportState
}
