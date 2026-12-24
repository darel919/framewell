package app.framewell.portable

import java.io.BufferedInputStream
import java.io.EOFException
import java.io.File
import java.io.InputStream
import java.util.zip.ZipException
import java.util.zip.ZipInputStream

class ArchiveReader(
    private val destination: File,
    private val limits: ArchiveLimits = ArchiveLimits(),
    private val freeBytes: (File) -> Long = File::getUsableSpace,
) {
    fun read(input: InputStream): ArchiveManifest {
        destination.mkdirs()
        val extraction = ArchiveExtraction(destination, limits, freeBytes)
        try {
            ZipInputStream(BufferedInputStream(input, COPY_BUFFER_BYTES)).use { extraction.consume(it) }
        } catch (error: ZipException) {
            throw ArchiveException(ArchiveFailure.notAnArchive, cause = error)
        } catch (error: EOFException) {
            throw ArchiveException(ArchiveFailure.notAnArchive, cause = error)
        }
        return extraction.finish()
    }
}
