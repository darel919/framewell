package app.framewell.media.proxy

import java.io.File
import java.io.IOException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ProxyCommitTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun aVerifiedReplacementPublishesTheVideoAndItsManifestTogether() {
        val output = File(folder.root, "proxy.mp4").apply { writeText("old video") }
        val manifest = File(folder.root, "manifest.json").apply { writeText("old manifest") }
        val candidate = File(folder.root, "proxy.candidate.mp4").apply { writeText("new video") }

        ProxyCommit(output, manifest).publish(candidate, "new manifest")

        assertEquals("new video", output.readText())
        assertEquals("new manifest", manifest.readText())
        assertFalse(candidate.exists())
    }

    @Test
    fun aFailedManifestCommitKeepsThePreviousVideoInPlace() {
        val output = File(folder.root, "proxy.mp4").apply { writeText("old video") }
        val manifest = File(folder.root, "manifest.json")
        manifest.mkdirs()
        File(manifest, "held").writeText("a non-empty directory blocks the manifest commit")
        val candidate = File(folder.root, "proxy.candidate.mp4").apply { writeText("new video") }

        val failure = runCatching { ProxyCommit(output, manifest).publish(candidate, "new manifest") }.exceptionOrNull()

        assertTrue(failure is IOException)
        assertEquals("old video", output.readText())
        assertFalse(File(folder.root, "proxy.mp4.previous").exists())
        assertFalse(File(folder.root, "proxy.mp4.publishing").exists())
        assertFalse(File(folder.root, "manifest.json.part").exists())
    }

    @Test
    fun recoveryRestoresThePreviousPairWhenTheNewManifestWasNotPublished() {
        val output = File(folder.root, "proxy.mp4")
        val manifest = File(folder.root, "manifest.json").apply { writeText("old manifest") }
        File(folder.root, "proxy.mp4.previous").writeText("old video")
        output.writeText("new video")
        File(folder.root, "proxy.mp4.publishing").writeText("new manifest")

        ProxyCommit(output, manifest).recover()

        assertEquals("old video", output.readText())
        assertEquals("old manifest", manifest.readText())
        assertFalse(File(folder.root, "proxy.mp4.previous").exists())
        assertFalse(File(folder.root, "proxy.mp4.publishing").exists())
    }

    @Test
    fun recoveryRestoresThePreviousProxyIfTheProcessStopsBeforeTheMarkerIsWritten() {
        val output = File(folder.root, "proxy.mp4")
        val manifest = File(folder.root, "manifest.json").apply { writeText("old manifest") }
        File(folder.root, "proxy.mp4.previous").writeText("old video")

        ProxyCommit(output, manifest).recover()

        assertEquals("old video", output.readText())
        assertEquals("old manifest", manifest.readText())
        assertFalse(File(folder.root, "proxy.mp4.previous").exists())
    }

    @Test
    fun recoveryKeepsTheNewPairWhenTheNewManifestWasPublished() {
        val output = File(folder.root, "proxy.mp4").apply { writeText("new video") }
        val manifest = File(folder.root, "manifest.json").apply { writeText("new manifest") }
        File(folder.root, "proxy.mp4.previous").writeText("old video")
        File(folder.root, "proxy.mp4.publishing").writeText("new manifest")

        ProxyCommit(output, manifest).recover()

        assertEquals("new video", output.readText())
        assertEquals("new manifest", manifest.readText())
        assertFalse(File(folder.root, "proxy.mp4.previous").exists())
        assertFalse(File(folder.root, "proxy.mp4.publishing").exists())
    }
}
