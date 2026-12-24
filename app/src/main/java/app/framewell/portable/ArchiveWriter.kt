package app.framewell.portable

import java.io.BufferedOutputStream
import java.io.Closeable
import java.io.InputStream
import java.io.OutputStream
import java.util.zip.Deflater
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

class ArchiveSource(
    val path: String,
    val kind: EntryKind,
    val source: String?,
    val label: String,
    val open: () -> InputStream?,
)

class ArchiveWriter(
    output: OutputStream,
    private val limits: ArchiveLimits = ArchiveLimits(),
    private val onCopied: (Long) -> Unit = {},
) : Closeable {
    private val zip = ZipOutputStream(BufferedOutputStream(output, COPY_BUFFER_BYTES)).apply {
        setLevel(Deflater.BEST_SPEED)
    }
    private val entries = mutableListOf<ArchiveEntry>()
    private var copiedBytes = 0L

    fun write(sources: List<ArchiveSource>) {
        if (sources.size > limits.maxEntries) throw ArchiveException(ArchiveFailure.tooManyEntries)
        sources.forEach { addEntry(it) }
        addManifest()
        zip.finish()
    }

    override fun close() {
        zip.close()
    }

    private fun addEntry(source: ArchiveSource) {
        val input = openOrFail(ArchiveFailure.sourceUnreadable, source.label) { source.open() }
        zip.putNextEntry(ZipEntry(source.path))
        val copied = input.use { copyEntry(it, zip) { after -> admit(after) } }
        zip.closeEntry()
        copiedBytes += copied.sizeBytes
        entries += ArchiveEntry(source.path, source.kind, source.source, copied.sizeBytes, copied.sha256)
    }

    private fun admit(entryBytes: Long) {
        if (entryBytes > limits.maxEntryBytes) throw ArchiveException(ArchiveFailure.entryTooLarge)
        if (copiedBytes + entryBytes > limits.maxTotalBytes) throw ArchiveException(ArchiveFailure.archiveTooLarge)
        onCopied(copiedBytes + entryBytes)
    }

    private fun addManifest() {
        val bytes = ArchiveJson.encode(ArchiveManifest(ARCHIVE_VERSION, entries)).toByteArray()
        zip.putNextEntry(ZipEntry(MANIFEST_NAME))
        zip.write(bytes)
        zip.closeEntry()
    }
}
