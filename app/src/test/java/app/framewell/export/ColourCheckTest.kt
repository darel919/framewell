package app.framewell.export

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ColourCheckTest {
    @Test
    fun hdrOutputTaggedWithHdrTransferAndBt2020Passes() {
        assertNull(ColourCheck.firstIssue(expectedHdr = true, found = ColourTags(ColourStandard.BT2020, ColourTransfer.HLG)))
        assertNull(ColourCheck.firstIssue(expectedHdr = true, found = ColourTags(ColourStandard.BT2020, ColourTransfer.PQ)))
    }

    @Test
    fun sdrOutputWithoutHdrTransferPasses() {
        assertNull(ColourCheck.firstIssue(expectedHdr = false, found = ColourTags(ColourStandard.BT709, ColourTransfer.SDR)))
        assertNull(ColourCheck.firstIssue(expectedHdr = false, found = ColourTags.UNTAGGED))
    }

    @Test
    fun hdrOutputWithUntaggedOrPartlyTaggedColourPasses() {
        assertNull(ColourCheck.firstIssue(expectedHdr = true, found = ColourTags.UNTAGGED))
        assertNull(ColourCheck.firstIssue(expectedHdr = true, found = ColourTags(ColourStandard.OTHER, ColourTransfer.HLG)))
    }

    @Test
    fun hdrOutputWithSdrTransferOrBt709IsReported() {
        val sdr = ColourTags(ColourStandard.BT709, ColourTransfer.SDR)
        val hlgBt709 = ColourTags(ColourStandard.BT709, ColourTransfer.HLG)
        assertEquals(ColourIssue(expectedHdr = true, found = sdr), ColourCheck.firstIssue(expectedHdr = true, found = sdr))
        assertEquals(ColourIssue(expectedHdr = true, found = hlgBt709), ColourCheck.firstIssue(expectedHdr = true, found = hlgBt709))
    }

    @Test
    fun sdrOutputTaggedHdrIsReported() {
        val pq = ColourTags(ColourStandard.BT2020, ColourTransfer.PQ)
        assertEquals(ColourIssue(expectedHdr = false, found = pq), ColourCheck.firstIssue(expectedHdr = false, found = pq))
    }
}
