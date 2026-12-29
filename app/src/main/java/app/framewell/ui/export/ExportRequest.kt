package app.framewell.ui.export

import android.net.Uri
import app.framewell.engine.Interchange
import app.framewell.export.ImageDepth
import app.framewell.export.ExportPreset
import app.framewell.export.ExportRange

sealed interface ExportRequest {
    data class Render(
        val preset: ExportPreset,
        val audioOnly: Boolean,
        val videoBitrate: Int = preset.videoBitrate,
        val saveToFolder: Boolean = false,
        val range: ExportRange? = null,
        val hdrOverride: String? = null,
    ) : ExportRequest

    data class Images(val depth: ImageDepth, val range: ExportRange?, val folder: Uri) : ExportRequest

    data class Timeline(val format: Interchange) : ExportRequest
}

internal fun ExportRequest.opensGallery(): Boolean = this is ExportRequest.Render && !audioOnly && !saveToFolder

internal fun ExportRequest.documentName(projectName: String): String = "$projectName.${extension()}"

internal fun ExportRequest.mimeType(): String = when (this) {
    is ExportRequest.Render -> if (audioOnly) MIME_AUDIO else MIME_VIDEO
    is ExportRequest.Images -> "image/png"
    is ExportRequest.Timeline -> MIME_ANY
}

private fun ExportRequest.extension(): String = when (this) {
    is ExportRequest.Render -> if (audioOnly) "m4a" else "mp4"
    is ExportRequest.Images -> "png"
    is ExportRequest.Timeline -> format.name
}

private const val MIME_VIDEO = "video/mp4"
private const val MIME_AUDIO = "audio/mp4"
private const val MIME_ANY = "*/*"
