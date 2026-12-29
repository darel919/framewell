package app.framewell.media

import android.content.Context
import android.net.Uri
import app.framewell.R
import java.io.File
import java.util.UUID

internal class ProjectMediaCopier(private val context: Context) {
    fun copy(source: Uri, name: String, sizeBytes: Long, projectDir: File): Uri {
        val target = File(File(projectDir, MEDIA_DIR), storedName(name))
        try {
            target.writeAtomically { temp -> copyExactly(source, temp, sizeBytes) }
        } catch (error: Exception) {
            throw ImportException(context.getString(R.string.import_copy_failed), error)
        }
        return Uri.fromFile(target)
    }

    private fun copyExactly(source: Uri, destination: File, expectedBytes: Long) {
        val copied = checkNotNull(context.contentResolver.openInputStream(source)).use { input ->
            destination.outputStream().use { output -> input.copyTo(output, COPY_BUFFER_BYTES) }
        }
        check(copied == expectedBytes) { "Copied $copied of $expectedBytes bytes" }
    }

    private fun storedName(name: String): String {
        val extension = name.substringAfterLast('.', "").filter(Char::isLetterOrDigit)
        val id = UUID.randomUUID().toString()
        return if (extension.isEmpty()) id else "$id.$extension"
    }

    companion object {
        const val MEDIA_DIR = "media"
        const val COPY_BUFFER_BYTES = 1 shl 20
    }
}
