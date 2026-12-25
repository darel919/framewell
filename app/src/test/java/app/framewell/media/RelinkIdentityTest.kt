package app.framewell.media

import app.framewell.media.source.SourceInfo
import app.framewell.model.Media
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class RelinkIdentityTest {
    private val offlineClip = Media(id = "clip", name = "clip.mov", sizeBytes = 1_000L, modifiedMs = 42L, edgeHash = "abc")

    @Test
    fun movedFileWithSameNameSizeTimeAndContentRelinks() {
        val moved = SourceInfo(name = "clip.mov", sizeBytes = 1_000L, modifiedMs = 42L, virtual = false)
        assertTrue(moved.isSameSourceAs(offlineClip) { "abc" })
    }

    @Test
    fun fileWithSameNameSizeAndTimeButDifferentContentStaysOffline() {
        val lookalike = SourceInfo(name = "clip.mov", sizeBytes = 1_000L, modifiedMs = 42L, virtual = false)
        assertFalse(lookalike.isSameSourceAs(offlineClip) { "xyz" })
    }
}
