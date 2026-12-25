package app.framewell.export

internal enum class ColourStandard { BT709, BT2020, OTHER }

internal enum class ColourTransfer { SDR, HLG, PQ, OTHER }

internal data class ColourTags(val standard: ColourStandard, val transfer: ColourTransfer) {
    val hdr: Boolean
        get() = transfer == ColourTransfer.HLG || transfer == ColourTransfer.PQ

    companion object {
        val UNTAGGED = ColourTags(ColourStandard.OTHER, ColourTransfer.OTHER)
    }
}

internal data class ColourIssue(val expectedHdr: Boolean, val found: ColourTags)

internal object ColourCheck {
    fun firstIssue(expectedHdr: Boolean, found: ColourTags): ColourIssue? =
        if (matches(expectedHdr, found)) null else ColourIssue(expectedHdr, found)

    private fun matches(expectedHdr: Boolean, found: ColourTags): Boolean =
        if (expectedHdr) !isSdrTransfer(found) && found.standard != ColourStandard.BT709 else !found.hdr

    private fun isSdrTransfer(found: ColourTags): Boolean = found.transfer == ColourTransfer.SDR
}
