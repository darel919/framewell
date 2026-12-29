package app.framewell.ui.inspector

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class LutRecordTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val record = LutRecord(
        digest = "sha256-abc",
        size = 33,
        atlasSize = 1089,
        approximated = false,
        domainMin = listOf(0f, 0f, 0f),
        domainMax = listOf(1f, 1f, 1f),
        interpretation = "declared",
        interpolation = "trilinear",
        atlasPrecision = "8bit",
    )

    @Test
    fun aSavedRecordIsReadBackOnlyWhileItsFileIsIntact() {
        val lutPath = File(folder.root, "grade.cube").path
        LutRecord.write(folder.root, record)
        assertEquals(record, LutRecord.readFor(lutPath))

        File(folder.root, "lut.json").writeText("{ not a record")
        assertNull(LutRecord.readFor(lutPath))
    }
}
