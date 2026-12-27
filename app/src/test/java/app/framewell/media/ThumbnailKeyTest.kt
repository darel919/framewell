package app.framewell.media

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class ThumbnailKeyTest {
    @Test
    fun aNewSourceRevisionOrTimeIsADifferentThumbnail() {
        val key = ThumbnailCache.ThumbnailKey("media-1", 1L, 500_000L)

        assertEquals(key, ThumbnailCache.ThumbnailKey("media-1", 1L, 500_000L))
        assertNotEquals(key, ThumbnailCache.ThumbnailKey("media-1", 2L, 500_000L))
        assertNotEquals(key, ThumbnailCache.ThumbnailKey("media-1", 1L, 750_000L))
    }
}
