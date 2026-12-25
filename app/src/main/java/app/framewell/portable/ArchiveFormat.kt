package app.framewell.portable

import kotlinx.serialization.Serializable

const val MANIFEST_NAME = "manifest.json"
const val PROJECT_NAME = "project.json"
const val PROJECT_FILE_EXTENSION = "fpf"
const val PROJECT_FILE_MIME = "application/vnd.framewell.project"

@Serializable
enum class EntryKind { project, media, lut }

@Serializable
data class ArchiveEntry(
    val path: String,
    val kind: EntryKind,
    val source: String? = null,
    val sizeBytes: Long,
    val sha256: String,
)
