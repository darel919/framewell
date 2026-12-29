package app.framewell.ui.mediapool

import app.framewell.model.Bin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BinMoveTest {
    private val bins = listOf(
        Bin(id = "a", name = "A"),
        Bin(id = "b", name = "B", parentId = "a"),
        Bin(id = "c", name = "C", parentId = "b"),
        Bin(id = "d", name = "D"),
    )

    @Test
    fun binMovesToTopLevelOrUnderAnotherBranch() {
        assertTrue(canMoveBin(bins, bins[1], parentId = null))
        assertTrue(canMoveBin(bins, bins[2], parentId = "d"))
    }

    @Test
    fun binCannotMoveUnderItselfOrItsDescendants() {
        val root = bins[0]
        assertFalse(canMoveBin(bins, root, parentId = "a"))
        assertFalse(canMoveBin(bins, root, parentId = "c"))
        assertEquals(listOf("d"), movableParents(bins, root).map { it.id })
    }
}
