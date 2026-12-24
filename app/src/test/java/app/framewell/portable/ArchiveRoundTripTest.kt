package app.framewell.portable

import java.io.ByteArrayInputStream
import java.io.File
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ArchiveRoundTripTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun extractsEveryEntryAndItsRecordedDigest() {
        val project = """{"crc":0,"formatVersion":2,"project":{}}""".toByteArray()
        val media = ByteArray(300_000) { (it * 31).toByte() }
        val lut = "LUT_3D_SIZE 2".toByteArray()
        val bytes = archiveBytes(
            listOf(
                sourceOf(PROJECT_NAME, EntryKind.project, project),
                sourceOf("media/0.mp4", EntryKind.media, media, "content://media/1"),
                sourceOf("luts/0.cube", EntryKind.lut, lut, "/data/luts/look.cube"),
            ),
        )
        val destination = folder.newFolder("import")

        val manifest = ArchiveReader(destination, ArchiveLimits(reserveBytes = 0L)).read(ByteArrayInputStream(bytes))

        assertEquals(ARCHIVE_VERSION, manifest.archiveVersion)
        assertEquals(listOf(PROJECT_NAME, "media/0.mp4", "luts/0.cube"), manifest.entries.map { it.path })
        assertArrayEquals(project, File(destination, PROJECT_NAME).readBytes())
        assertArrayEquals(media, File(destination, "media/0.mp4").readBytes())
        assertArrayEquals(lut, File(destination, "luts/0.cube").readBytes())
        val mediaEntry = manifest.entries[1]
        assertEquals(media.size.toLong(), mediaEntry.sizeBytes)
        assertEquals(sha256Hex(media), mediaEntry.sha256)
        assertEquals("content://media/1", mediaEntry.source)
    }
}
