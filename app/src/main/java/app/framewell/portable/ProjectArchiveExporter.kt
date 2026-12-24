package app.framewell.portable

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import app.framewell.engine.ProjectSession
import app.framewell.model.Project
import java.io.ByteArrayInputStream
import java.io.File
import java.io.InputStream
import kotlin.coroutines.coroutineContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class ProjectArchiveExporter(private val context: Context) {
    suspend fun exportArchive(directory: File, destination: Uri, onProgress: (ArchiveProgress) -> Unit) {
        withContext(Dispatchers.IO) {
            try {
                write(directory, destination, onProgress)
            } catch (error: Throwable) {
                removePartial(destination)
                throw error
            }
        }
    }

    private suspend fun write(directory: File, destination: Uri, onProgress: (ArchiveProgress) -> Unit) {
        val snapshot = snapshotOf(directory)
        val planned = plannedSources(snapshot.project)
        val total = snapshot.bytes.size.toLong() + planned.sumOf { it.sizeHint }
        val reporter = ProgressReporter(total, coroutineContext, onProgress)
        val output = openOrFail(ArchiveFailure.destinationUnwritable, null) {
            context.contentResolver.openOutputStream(destination, "wt")
        }
        ArchiveWriter(output, onCopied = reporter::update).use { writer ->
            writer.write(listOf(projectSource(snapshot.bytes)) + planned.map { referenceSource(it) })
        }
    }

    private suspend fun snapshotOf(directory: File): ExportSnapshot {
        val file = File(directory, PROJECT_NAME)
        if (!file.isFile) throw ArchiveException(ArchiveFailure.missingProject)
        return ProjectSession.open(directory, "").use { session ->
            ExportSnapshot(session.state.value.project, file.readBytes())
        }
    }

    private fun projectSource(bytes: ByteArray): ArchiveSource =
        ArchiveSource(PROJECT_NAME, EntryKind.project, null, PROJECT_NAME) { ByteArrayInputStream(bytes) }

    private fun referenceSource(planned: PlannedSource): ArchiveSource =
        ArchiveSource(planned.path, planned.kind, planned.source, planned.label) {
            if (planned.kind == EntryKind.lut) File(planned.source).inputStream() else openMedia(Uri.parse(planned.source))
        }

    private fun openMedia(uri: Uri): InputStream? =
        if (uri.scheme == "file") File(uri.path.orEmpty()).inputStream() else context.contentResolver.openInputStream(uri)

    private fun removePartial(destination: Uri) {
        runCatching { DocumentsContract.deleteDocument(context.contentResolver, destination) }
            .onSuccess { removed -> if (!removed) context.recordArchiveWarning(PARTIAL_LEFT) }
            .onFailure { error -> context.recordArchiveWarning("$PARTIAL_LEFT: ${error::class.java.simpleName}") }
    }

    private class ExportSnapshot(val project: Project, val bytes: ByteArray)

    private companion object {
        const val PARTIAL_LEFT = "A partial archive could not be removed"
    }
}
