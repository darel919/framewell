package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Rate
import java.io.File
import java.nio.file.Files
import java.security.MessageDigest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Test

class ExportJobFactoryTest {
    @Test
    fun m09QueuedJobsKeepTheirSequenceSnapshotAndExplicitHdrTargetThroughEditsAndRecovery() {
        val root = Files.createTempDirectory("framewell-export-factory-").toFile()
        try {
            val projectDir = File(root, "project").apply { mkdirs() }
            val projectFile = File(projectDir, PROJECT_FILE).apply { writeText("original project") }
            val requests = mutableListOf<ExportAdmissionRequest>()
            val factory = ExportJobFactory(
                root = File(root, "workspaces"),
                snapshotDigest = { file -> digest(file) },
                admit = { request ->
                    requests += request
                    Admission(
                        workspaceKey = "${request.sequenceId}-${request.hdrOverride}",
                        startUs = request.range?.startUs ?: 0L,
                        endUs = request.range?.endUs,
                    )
                },
            )
            val preset = ExportPreset(
                id = "hdr",
                kind = PresetKind.Delivery,
                codec = "hevc",
                shortEdge = 1080,
                frameRate = Rate.whole(30),
                videoMime = "video/hevc",
                videoBitrate = 12_000_000,
                videoBitrateRange = 8_000_000..20_000_000,
                hdr = true,
            )
            val pq = factory.create(projectDir, "sequence-pq", preset, null, false, 12_000_000, null, false, "pq")
            val pqSnapshot = ExportWorkspace(File(root, "workspaces"), checkNotNull(pq.workspaceKey)).snapshotProject
            projectFile.writeText("edited project")
            val hlg = factory.create(projectDir, "sequence-pq", preset, null, false, 12_000_000, null, false, "hlg")
            val hlgSnapshot = ExportWorkspace(File(root, "workspaces"), checkNotNull(hlg.workspaceKey)).snapshotProject

            assertEquals("sequence-pq", pq.sequenceId)
            assertEquals("pq", pq.hdrOverride)
            assertEquals("original project", pqSnapshot.readText())
            assertEquals(pq.snapshotSha256, digest(pqSnapshot))
            assertEquals("sequence-pq", hlg.sequenceId)
            assertEquals("hlg", hlg.hdrOverride)
            assertEquals("edited project", hlgSnapshot.readText())
            assertEquals(hlg.snapshotSha256, digest(hlgSnapshot))
            assertNotEquals(pq.workspaceKey, hlg.workspaceKey)
            assertEquals(listOf("pq", "hlg"), requests.map(ExportAdmissionRequest::hdrOverride))
            assertTrue(requests.all { it.preset.hdr })
            for (edit in listOf("duplicate sequence", "apply SDR master", "undo master", "redo master")) {
                projectFile.writeText(edit)
                val recovered = CoreJson.format.decodeFromString(
                    PendingExport.serializer(),
                    CoreJson.format.encodeToString(PendingExport.serializer(), pq),
                )
                assertEquals("sequence-pq", recovered.sequenceId)
                assertEquals("pq", recovered.hdrOverride)
                assertEquals(pq.workspaceKey, recovered.workspaceKey)
                assertEquals(recovered.snapshotSha256, digest(pqSnapshot))
                assertEquals("original project", pqSnapshot.readText())
                assertEquals("edited project", hlgSnapshot.readText())
            }
            val refusal = ExportJobFactory(
                root = File(root, "refused"),
                snapshotDigest = { file -> digest(file) },
                admit = { request ->
                    assertTrue(request.busy)
                    assertEquals("duplicate", request.sequenceId)
                    Admission(refusal = AdmissionRefusal.Busy)
                },
            )
            val failure = assertThrows(ExportRefused::class.java) {
                refusal.create(projectDir, "duplicate", preset, null, false, 12_000_000, null, true, "hlg")
            }
            assertEquals(AdmissionRefusal.Busy, failure.refusal)
            assertFalse(File(root, "refused").exists())
            assertEquals(pq.snapshotSha256, digest(pqSnapshot))
        } finally {
            root.deleteRecursively()
        }
    }

    private fun digest(file: File): String = MessageDigest.getInstance("SHA-256")
        .digest(file.readBytes())
        .joinToString("") { byte -> "%02x".format(byte.toInt() and 0xff) }
}
