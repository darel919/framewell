package app.framewell.portable

import java.io.ByteArrayOutputStream
import java.io.File
import java.util.zip.ZipInputStream

internal class ArchiveExtraction(
    private val destination: File,
    private val limits: ArchiveLimits,
    private val freeBytes: (File) -> Long,
) {
    private val extracted = linkedMapOf<String, CopiedEntry>()
    private var manifestBytes: ByteArray? = null
    private var copiedBytes = 0L

    fun consume(zip: ZipInputStream) {
        while (true) {
            val entry = zip.nextEntry ?: return
            if (entry.name == MANIFEST_NAME) readManifest(zip) else extract(zip, entry.name)
        }
    }

    fun finish(): ArchiveManifest {
        val bytes = manifestBytes ?: throw ArchiveException(ArchiveFailure.notAnArchive)
        val manifest = ArchiveJson.decode(bytes)
        manifest.verify(extracted)
        return manifest
    }

    private fun readManifest(zip: ZipInputStream) {
        if (manifestBytes != null) throw ArchiveException(ArchiveFailure.notAnArchive)
        val buffer = ByteArrayOutputStream()
        copyEntry(zip, buffer) { copied ->
            if (copied > limits.maxManifestBytes) throw ArchiveException(ArchiveFailure.invalidManifest)
        }
        manifestBytes = buffer.toByteArray()
    }

    private fun extract(zip: ZipInputStream, name: String) {
        if (!ArchivePath.isKnown(name)) throw ArchiveException(ArchiveFailure.unsafeEntry)
        if (name in extracted) throw ArchiveException(ArchiveFailure.notAnArchive)
        if (extracted.size >= limits.maxEntries) throw ArchiveException(ArchiveFailure.tooManyEntries)
        val target = File(destination, name)
        target.parentFile?.mkdirs()
        val copied = target.outputStream().use { output -> copyEntry(zip, output) { admit(it) } }
        copiedBytes += copied.sizeBytes
        extracted[name] = copied
    }

    private fun admit(entryBytes: Long) {
        if (entryBytes > limits.maxEntryBytes) throw ArchiveException(ArchiveFailure.entryTooLarge)
        if (copiedBytes + entryBytes > limits.maxTotalBytes) throw ArchiveException(ArchiveFailure.archiveTooLarge)
        if (freeBytes(destination) < limits.reserveBytes) throw ArchiveException(ArchiveFailure.noSpace)
    }
}
