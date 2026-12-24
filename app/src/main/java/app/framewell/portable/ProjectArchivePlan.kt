package app.framewell.portable

import app.framewell.model.Clip
import app.framewell.model.Project
import java.io.File

internal class PlannedSource(
    val path: String,
    val kind: EntryKind,
    val source: String,
    val label: String,
    val sizeHint: Long,
)

internal fun plannedSources(project: Project): List<PlannedSource> = mediaSources(project) + lutSources(project)

private const val FALLBACK_MEDIA_LABEL = "a media file"

private fun mediaSources(project: Project): List<PlannedSource> = project.media
    .distinctBy { it.uri }
    .mapIndexed { index, media ->
        PlannedSource(
            path = ArchivePath.media(index, media.name),
            kind = EntryKind.media,
            source = media.uri,
            label = media.name.ifBlank { FALLBACK_MEDIA_LABEL },
            sizeHint = media.sizeBytes,
        )
    }

private fun lutSources(project: Project): List<PlannedSource> = project.clips()
    .mapNotNull { it.lutPath }
    .distinct()
    .mapIndexed { index, path ->
        val name = File(path).name
        PlannedSource(
            path = ArchivePath.lut(index, name),
            kind = EntryKind.lut,
            source = path,
            label = name,
            sizeHint = 0L,
        )
    }

private fun Project.clips(): List<Clip> = (tracks + sequences.flatMap { it.tracks }).flatMap { it.clips }
