package app.framewell.ui.viewer.guides

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.unit.IntSize
import app.framewell.ui.viewer.overlay.pictureRect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val DELTA = 0.01f

class GuideGeometryTest {
    private val portraitInSquareViewport = pictureRect(IntSize(1000, 1000), 1080, 1920)

    @Test
    fun safeZoneStaysInsideTheLetterboxedPicture() {
        val zone = insetRect(portraitInSquareViewport, requireNotNull(SafeZone.Reels.insets))

        assertWithin(portraitInSquareViewport, zone)
        assertEquals(portraitInSquareViewport.center.x, zone.center.x, DELTA)
    }

    @Test
    fun captionSafeAreaIsCenteredInsideThePicture() {
        val area = insetRect(portraitInSquareViewport, CaptionSafeInsets)

        assertWithin(portraitInSquareViewport, area)
        assertTrue(area.width < portraitInSquareViewport.width)
        assertEquals(portraitInSquareViewport.center.x, area.center.x, DELTA)
        assertEquals(portraitInSquareViewport.center.y, area.center.y, DELTA)
    }

    @Test
    fun coverCropOfWiderPictureKeepsFullHeightCenteredAtTheTargetAspect() {
        val picture = Rect(0f, 0f, 1600f, 900f)

        val crop = coverCropRect(picture, COVER_CROP_ASPECT)

        assertEquals(COVER_CROP_ASPECT, crop.width / crop.height, DELTA)
        assertEquals(picture.height, crop.height, DELTA)
        assertEquals(picture.center.x, crop.center.x, DELTA)
    }

    @Test
    fun coverCropOfNarrowerPictureKeepsFullWidthCenteredVertically() {
        val picture = Rect(0f, 0f, 1080f, 1920f)

        val crop = coverCropRect(picture, 1f)

        assertEquals(picture.width, crop.width, DELTA)
        assertEquals(1f, crop.width / crop.height, DELTA)
        assertEquals(picture.center.y, crop.center.y, DELTA)
    }

    @Test
    fun coverCropOfEmptyPictureStaysEmptyInsteadOfNonFinite() {
        val crop = coverCropRect(Rect.Zero, COVER_CROP_ASPECT)

        assertEquals(0f, crop.width, DELTA)
        assertEquals(0f, crop.height, DELTA)
    }

    private fun assertWithin(outer: Rect, inner: Rect) {
        assertTrue(inner.left >= outer.left)
        assertTrue(inner.top >= outer.top)
        assertTrue(inner.right <= outer.right)
        assertTrue(inner.bottom <= outer.bottom)
    }
}
