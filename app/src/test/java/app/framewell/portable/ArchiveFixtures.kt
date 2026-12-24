package app.framewell.portable

import java.io.ByteArrayOutputStream
import java.security.MessageDigest
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

fun sha256Hex(bytes: ByteArray): String =
    MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

fun sourceOf(path: String, kind: EntryKind, bytes: ByteArray, source: String? = null): ArchiveSource =
    ArchiveSource(path, kind, source, path) { bytes.inputStream() }

fun archiveBytes(sources: List<ArchiveSource>, limits: ArchiveLimits = ArchiveLimits()): ByteArray {
    val output = ByteArrayOutputStream()
    ArchiveWriter(output, limits).use { it.write(sources) }
    return output.toByteArray()
}

fun emptyManifest(version: Int = ARCHIVE_VERSION) = ArchiveManifest(version, emptyList())

fun rawZip(entries: List<Pair<String, ByteArray>>, manifest: ArchiveManifest): ByteArray {
    val output = ByteArrayOutputStream()
    ZipOutputStream(output).use { zip ->
        entries.forEach { (name, bytes) -> zip.addEntry(name, bytes) }
        zip.addEntry(MANIFEST_NAME, ArchiveJson.encode(manifest).toByteArray())
    }
    return output.toByteArray()
}

private fun ZipOutputStream.addEntry(name: String, bytes: ByteArray) {
    putNextEntry(ZipEntry(name))
    write(bytes)
    closeEntry()
}
