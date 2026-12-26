package app.framewell.portable

import android.content.Context
import android.net.Uri
import app.framewell.library.ProjectLibrary
import app.framewell.media.ProxyService
import app.framewell.media.source.readSourceInfo
import java.io.File
import java.io.InputStream
import kotlin.coroutines.coroutineContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class ProjectArchiveImporter(private val context: Context, private val library: ProjectLibrary) {
    suspend fun importArchive(source: Uri, onProgress: (ArchiveProgress) -> Unit) {
        withContext(Dispatchers.IO) {
            val directory = library.newDirectory()
            try {
                val entries = extract(source, directory, onProgress)
                val videos = ArchiveRules.rebase(directory, Uri.fromFile(directory).toString(), entries)
                videos.forEach { ProxyService.enqueue(context, directory, it) }
            } catch (error: Throwable) {
                discard(directory)
                throw error
            }
        }
    }

    private suspend fun extract(source: Uri, directory: File, onProgress: (ArchiveProgress) -> Unit): List<ArchiveEntry> {
        val reporter = ProgressReporter(readSourceInfo(context, source).sizeBytes, coroutineContext, onProgress)
        return openArchive(source).use { input ->
            ArchiveReader(directory).read(ProgressInputStream(input) { reporter.update(it) })
        }
    }

    private fun openArchive(source: Uri): InputStream =
        openOrFail(ArchiveFailure.unreadable, null) { context.contentResolver.openInputStream(source) }

    private fun discard(directory: File) {
        if (!directory.deleteRecursively()) context.recordArchiveWarning(PARTIAL_IMPORT_LEFT)
    }
}

private const val PARTIAL_IMPORT_LEFT = "A partial archive import could not be removed"
