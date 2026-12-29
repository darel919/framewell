package app.framewell.ui.captions

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CaptionImportOffsetTest {
    @Test
    fun startChoicesResolveToSequenceStartPlayheadOrTypedSeconds() {
        assertEquals(0L, importOffsetUs(CaptionStart.sequenceStart, 4_000_000L, "9"))
        assertEquals(4_000_000L, importOffsetUs(CaptionStart.playhead, 4_000_000L, "9"))
        assertEquals(1_500_000L, importOffsetUs(CaptionStart.custom, 4_000_000L, "1.5"))
    }

    @Test
    fun customOffsetRejectsNegativeAndEmptyText() {
        assertNull(importOffsetUs(CaptionStart.custom, 0L, "-1"))
        assertNull(importOffsetUs(CaptionStart.custom, 0L, ""))
    }
}
