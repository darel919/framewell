package app.framewell.portable

import java.io.ByteArrayOutputStream
import java.io.File
import java.util.zip.ZipInputStream

internal class ArchiveExtraction(
    private val destination: File,
    private val freeBytes: (File) -> Long,
) {
    private val extracted = linkedMapOf<String, CopiedEntry>()
    private var manifestBytes: ByteArray? = null
    private var copiedBytes = 0L

    fun consume(zip: ZipInputStream) {
        while (true) {
            val entry = zip.nextEntry ?: return
            val allowance = ArchiveRules.allowEntry(entry.name, seenNames(), copiedBytes)
            if (entry.name == MANIFEST_NAME) readManifest(zip, allowance) else extract(zip, entry.name, allowance)
        }
    }

    fun finish(): List<ArchiveEntry> = ArchiveRules.verify(manifestBytes?.decodeToString(), extracted)

    private fun seenNames(): List<String> = extracted.keys.toList() + listOfNotNull(MANIFEST_NAME.takeIf { manifestBytes != null })

    private fun readManifest(zip: ZipInputStream, allowance: Allowance) {
        val buffer = ByteArrayOutputStream()
        copyEntry(zip, buffer, allowance::admit)
        manifestBytes = buffer.toByteArray()
    }

    private fun extract(zip: ZipInputStream, name: String, allowance: Allowance) {
        val target = File(destination, name)
        target.parentFile?.mkdirs()
        val copied = target.outputStream().use { output ->
            copyEntry(zip, output) { entryBytes -> admit(allowance, entryBytes) }
        }
        copiedBytes += copied.sizeBytes
        extracted[name] = copied
    }

    private fun admit(allowance: Allowance, entryBytes: Long) {
        allowance.admit(entryBytes)
        if (freeBytes(destination) < allowance.minFreeBytes) throw ArchiveException(ArchiveFailure.noSpace)
    }
}
