package app.framewell.portable

import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

const val ARCHIVE_VERSION = 1
const val MANIFEST_NAME = "manifest.json"
const val PROJECT_NAME = "project.json"
const val MEDIA_DIRECTORY = "media"
const val LUT_DIRECTORY = "luts"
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

@Serializable
data class ArchiveManifest(val archiveVersion: Int, val entries: List<ArchiveEntry>)

internal object ArchiveJson {
    private val format = Json { ignoreUnknownKeys = true }

    fun encode(manifest: ArchiveManifest): String = format.encodeToString(ArchiveManifest.serializer(), manifest)

    fun decode(bytes: ByteArray): ArchiveManifest = try {
        format.decodeFromString(ArchiveManifest.serializer(), bytes.decodeToString())
    } catch (error: SerializationException) {
        throw ArchiveException(ArchiveFailure.invalidManifest, cause = error)
    }
}
