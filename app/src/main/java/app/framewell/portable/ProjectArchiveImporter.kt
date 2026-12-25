package app.framewell.portable

import android.content.Context
import android.net.Uri
import app.framewell.engine.Command
import app.framewell.engine.ProjectSession
import app.framewell.library.ProjectLibrary
import app.framewell.media.ProxyService
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Media
import app.framewell.model.MediaKind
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
                val manifest = extract(source, directory, onProgress)
                rebase(directory, manifest)
            } catch (error: Throwable) {
                discard(directory)
                throw error
            }
        }
    }

    private suspend fun extract(source: Uri, directory: File, onProgress: (ArchiveProgress) -> Unit): ArchiveManifest {
        val reporter = ProgressReporter(readSourceInfo(context, source).sizeBytes, coroutineContext, onProgress)
        return openArchive(source).use { input ->
            ArchiveReader(directory).read(ProgressInputStream(input) { reporter.update(it) })
        }
    }

    private fun openArchive(source: Uri): InputStream =
        openOrFail(ArchiveFailure.unreadable, null) { context.contentResolver.openInputStream(source) }

    private suspend fun rebase(directory: File, manifest: ArchiveManifest) {
        ProjectSession.open(directory, "").use { session ->
            val plan = rebasePlan(
                session.state.value.project,
                mediaReferences(manifest, directory),
                lutReferences(manifest, directory),
            )
            if (!plan.isEmpty) {
                if (session.state.value.readOnly) throw ArchiveException(ArchiveFailure.projectReadOnly)
                plan.media.forEach { session.applyProject(it) }
                plan.timelines.forEach { (sequenceId, commands) -> session.apply(sequenceId, Command.Batch(commands)) }
            }
            enqueueProxies(directory, session.state.value.project.media)
        }
    }

    private fun mediaReferences(manifest: ArchiveManifest, directory: File): Map<String, String> =
        references(manifest, EntryKind.media, directory) { Uri.fromFile(it).toString() }

    private fun lutReferences(manifest: ArchiveManifest, directory: File): Map<String, String> =
        references(manifest, EntryKind.lut, directory) { it.absolutePath }

    private fun references(
        manifest: ArchiveManifest,
        kind: EntryKind,
        directory: File,
        target: (File) -> String,
    ): Map<String, String> = manifest.entries
        .filter { it.kind == kind }
        .mapNotNull { entry -> entry.source?.let { source -> source to target(File(directory, entry.path)) } }
        .toMap()

    private fun enqueueProxies(directory: File, media: List<Media>) {
        media.filter { it.kind == MediaKind.video }.forEach { ProxyService.enqueue(context, directory, it) }
    }

    private fun discard(directory: File) {
        if (!directory.deleteRecursively()) context.recordArchiveWarning(PARTIAL_IMPORT_LEFT)
    }
}

private const val PARTIAL_IMPORT_LEFT = "A partial archive import could not be removed"
