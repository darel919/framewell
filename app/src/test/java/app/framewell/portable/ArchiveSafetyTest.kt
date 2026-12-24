package app.framewell.portable

import java.io.ByteArrayInputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ArchiveSafetyTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun rejectsEntriesOutsideTheArchiveNamespace() {
        val names = listOf("../escape.json", "/etc/escape.json", "media\\..\\escape.mov", "media/../escape.mov")
        names.forEach { name ->
            assertRejected(ArchiveFailure.unsafeEntry, rawZip(listOf(name to ByteArray(4)), emptyManifest()))
        }
    }

    @Test
    fun rejectsFilesThatDoNotMatchTheirManifestDigest() {
        val project = "{}".toByteArray()
        val manifest = ArchiveManifest(
            ARCHIVE_VERSION,
            listOf(ArchiveEntry(PROJECT_NAME, EntryKind.project, null, project.size.toLong(), "0".repeat(64))),
        )
        assertRejected(ArchiveFailure.hashMismatch, rawZip(listOf(PROJECT_NAME to project), manifest))
    }

    @Test
    fun stopsAtTheEntryCapUsingBytesReadNotTheDeclaredSize() {
        val project = ByteArray(100)
        val manifest = ArchiveManifest(
            ARCHIVE_VERSION,
            listOf(ArchiveEntry(PROJECT_NAME, EntryKind.project, null, 1L, sha256Hex(project))),
        )
        assertRejected(
            ArchiveFailure.entryTooLarge,
            rawZip(listOf(PROJECT_NAME to project), manifest),
            ArchiveLimits(maxEntryBytes = 16L, reserveBytes = 0L),
        )
    }

    @Test
    fun rejectsArchivesWrittenByNewerVersions() {
        val project = "{}".toByteArray()
        val manifest = ArchiveManifest(
            ARCHIVE_VERSION + 1,
            listOf(ArchiveEntry(PROJECT_NAME, EntryKind.project, null, project.size.toLong(), sha256Hex(project))),
        )
        assertRejected(ArchiveFailure.newerVersion, rawZip(listOf(PROJECT_NAME to project), manifest))
    }

    private fun assertRejected(
        expected: ArchiveFailure,
        bytes: ByteArray,
        limits: ArchiveLimits = ArchiveLimits(reserveBytes = 0L),
    ) {
        val error = assertThrows(ArchiveException::class.java) {
            ArchiveReader(folder.newFolder(), limits).read(ByteArrayInputStream(bytes))
        }
        assertEquals(expected, error.failure)
    }
}
