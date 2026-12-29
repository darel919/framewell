package app.framewell.ui.feedback

import android.content.Context
import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreException

private val coreCodes: Map<String, Int> = mapOf(
    "core.internalError" to R.string.native_error_core_internal,
    "core.bufferLength" to R.string.native_error_core_buffer,
    "preview.closed" to R.string.native_error_preview_closed,
    "preview.invalidSize" to R.string.native_error_preview_size,
    "preview.hardwareLayer" to R.string.native_error_preview_hardware_layer,
    "preview.programUnavailable" to R.string.native_error_preview_program,
    "preview.noGpuRenderer" to R.string.native_error_preview_no_gpu,
    "external.closed" to R.string.native_error_external_closed,
    "external.invalidViewing" to R.string.native_error_external_viewing,
    "external.invalidHdrTransfer" to R.string.native_error_external_hdr_transfer,
    "external.invalidHdrOffset" to R.string.native_error_external_hdr_offset,
    "external.invalidHdrSize" to R.string.native_error_external_hdr_size,
    "external.hdrFrameLength" to R.string.native_error_external_hdr_length,
    "matting.invalidMask" to R.string.native_error_matting_mask,
    "matting.noPicture" to R.string.native_error_matting_picture,
    "origin.unavailable" to R.string.native_error_origin,
    "recovery.backupMissing" to R.string.native_error_backup_missing,
    "scope.unknownTap" to R.string.native_error_scope_channel,
    "project.newerVersion" to R.string.native_error_project_newer,
    "interchange.reverseClips" to R.string.native_error_interchange_reverse,
)

private val rendererCodes: Map<String, Int> = mapOf(
    "renderer.missing" to R.string.native_error_renderer_missing,
    "renderer.incomplete" to R.string.native_error_renderer_incomplete,
    "renderer.invalid" to R.string.native_error_renderer_invalid,
    "renderer.timeout" to R.string.native_error_renderer_timeout,
    "renderer.failed" to R.string.native_error_renderer_failed,
    "renderer.hdr" to R.string.native_error_renderer_hdr,
    "renderer.limit" to R.string.native_error_renderer_limit,
    "renderer.busy" to R.string.native_error_renderer_busy,
    "renderer.fallback" to R.string.native_error_renderer_fallback,
    "renderer.unavailable" to R.string.native_error_renderer_unavailable,
    "renderer.unsupported" to R.string.native_error_renderer_unsupported,
)

fun Throwable.userMessage(context: Context): String {
    val text = if (this is CoreException) localisedCoreText(context, message) else message
    return text ?: context.getString(R.string.error_unexpected)
}

private fun localisedCoreText(context: Context, message: String?): String? {
    val res = codeText(message) ?: return message
    return context.getString(res)
}

@StringRes
private fun codeText(message: String?): Int? {
    val code = message?.substringBefore(':')?.trim() ?: return null
    return coreCodes[code] ?: rendererCodes[code]
}
