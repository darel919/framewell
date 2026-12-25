package app.framewell.export

import kotlinx.serialization.Serializable

@Serializable
internal enum class ColourStandard { BT709, BT2020, OTHER }

@Serializable
internal enum class ColourTransfer { SDR, HLG, PQ, OTHER }

@Serializable
internal data class ColourTags(val standard: ColourStandard, val transfer: ColourTransfer) {
    companion object {
        val UNTAGGED = ColourTags(ColourStandard.OTHER, ColourTransfer.OTHER)
    }
}

@Serializable
internal data class ColourIssue(val expectedHdr: Boolean, val found: ColourTags)
