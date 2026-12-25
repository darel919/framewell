package app.framewell.export

import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.timelineProject
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test

class OriginalsPreflightTest {
    private val readable = setOf("content://reel/a.mov")
    private val preflight = OriginalsPreflight { uri -> uri in readable }

    @Test
    fun offlineSourceIsListedSoExportIsRefusedWithItsName() = runBlocking {
        val project = projectWith(
            Media(id = "a", name = "a.mov", uri = "content://reel/a.mov"),
            Media(id = "b", name = "b.mov", uri = "content://reel/b.mov", offline = true),
        )
        assertEquals(listOf(PendingSource("b.mov", "content://reel/b.mov")), preflight.missing(project))
    }

    @Test
    fun unreadableSourceIsListedEvenWhenNotFlaggedOffline() = runBlocking {
        val project = projectWith(Media(id = "c", name = "c.mov", uri = "content://reel/c.mov"))
        assertEquals(listOf(PendingSource("c.mov", "content://reel/c.mov")), preflight.missing(project))
    }

    private fun projectWith(vararg media: Media): Project {
        val clips = media.map { Clip(id = "clip-${it.id}", mediaId = it.id) }
        return timelineProject(listOf(Track(id = "track-v1", clips = clips))).copy(media = media.toList())
    }
}
