package app.framewell.ui.viewer

import org.junit.Assert.assertEquals
import org.junit.Test

class SourceMarksTest {
    @Test
    fun inAndOutMarksDefineTheRangeAndMissingOutUsesTheSourceEnd() {
        val marks = SourceMarks().withIn(1_000_000L).withOut(4_000_000L)

        assertEquals(3_000_000L, marks.lengthUs(10_000_000L))
        assertEquals(8_000_000L, SourceMarks(inUs = 2_000_000L).lengthUs(10_000_000L))
    }

    @Test
    fun movingOneMarkPastTheOtherDropsTheOtherMark() {
        val marks = SourceMarks(inUs = 1_000_000L, outUs = 4_000_000L)

        assertEquals(SourceMarks(inUs = 5_000_000L, outUs = null), marks.withIn(5_000_000L))
        assertEquals(SourceMarks(inUs = null, outUs = 0L), marks.withOut(0L))
    }
}
