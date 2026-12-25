package app.framewell.ui.timeline

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ClipActionsMenuTest {
    @Test
    fun longPressOnUnselectedClipReplacesSelection() {
        assertTrue(selectsOnLongPress(setOf("a"), "b"))
    }

    @Test
    fun longPressInsideExistingSelectionKeepsIt() {
        assertFalse(selectsOnLongPress(setOf("a", "b"), "b"))
    }
}
