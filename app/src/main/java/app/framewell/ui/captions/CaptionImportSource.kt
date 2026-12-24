package app.framewell.ui.captions

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import app.framewell.R
import app.framewell.engine.SubtitleFormat
import java.io.ByteArrayOutputStream
import java.io.IOException

private const val MAX_SUBTITLE_BYTES = 8 * 1024 * 1024
private const val READ_BUFFER_BYTES = 64 * 1024

internal class SubtitleSource(val name: String, val format: SubtitleFormat, val bytes: ByteArray)

internal fun readSubtitleSource(context: Context, uri: Uri): SubtitleSource {
    val name = displayName(context, uri)
    val format = subtitleFormatOf(name)
        ?: throw IllegalArgumentException(context.getString(R.string.captions_import_unsupported_file))
    return SubtitleSource(name, format, readBounded(context, uri))
}

internal fun subtitleFormatOf(fileName: String): SubtitleFormat? =
    when (fileName.substringAfterLast('.', "").lowercase()) {
        "srt" -> SubtitleFormat.srt
        "vtt" -> SubtitleFormat.webVtt
        "ass", "ssa" -> SubtitleFormat.assSsa
        "ttml", "dfxp", "xml" -> SubtitleFormat.ttml
        else -> null
    }

private fun displayName(context: Context, uri: Uri): String {
    val cursor = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
    val name = cursor?.use { if (it.moveToFirst()) it.getString(0) else null }
    return name ?: uri.lastPathSegment.orEmpty()
}

private fun readBounded(context: Context, uri: Uri): ByteArray {
    val input = context.contentResolver.openInputStream(uri)
        ?: throw IOException(context.getString(R.string.captions_import_unreadable))
    return input.use { stream ->
        val output = ByteArrayOutputStream()
        val buffer = ByteArray(READ_BUFFER_BYTES)
        while (true) {
            val read = stream.read(buffer)
            if (read < 0) break
            if (output.size() + read > MAX_SUBTITLE_BYTES) {
                throw IOException(context.getString(R.string.captions_import_too_large))
            }
            output.write(buffer, 0, read)
        }
        output.toByteArray()
    }
}
