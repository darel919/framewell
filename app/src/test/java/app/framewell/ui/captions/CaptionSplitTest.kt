package app.framewell.ui.captions

import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CaptionSplitTest {
    private val caption = Clip(id = "c", kind = ClipKind.caption, startUs = 1_000_000L, durationUs = 2_000_000L)

    @Test
    fun playheadInsideTheCaptionSplitsAtThatPoint() {
        assertEquals(Command.Split("c", 2_000_000L), splitCaptionCommand(caption, 2_000_000L))
        assertEquals(setOf("c"), splittableCaptionIds(listOf(caption), 2_000_000L))
    }

    @Test
    fun playheadOnOrOutsideTheEdgesDoesNotSplit() {
        assertNull(splitCaptionCommand(caption, 1_000_000L))
        assertNull(splitCaptionCommand(caption, 3_000_000L))
        assertEquals(emptySet<String>(), splittableCaptionIds(listOf(caption), 3_500_000L))
    }
}
