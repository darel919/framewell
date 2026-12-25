package app.framewell.export

import android.media.MediaFormat

internal object MediaColourTags {
    fun of(format: MediaFormat): ColourTags = ColourTags(
        standard = standardOf(format.getInteger(MediaFormat.KEY_COLOR_STANDARD, 0)),
        transfer = transferOf(format.getInteger(MediaFormat.KEY_COLOR_TRANSFER, 0)),
    )

    private fun standardOf(code: Int): ColourStandard = when (code) {
        MediaFormat.COLOR_STANDARD_BT709 -> ColourStandard.BT709
        MediaFormat.COLOR_STANDARD_BT2020 -> ColourStandard.BT2020
        else -> ColourStandard.OTHER
    }

    private fun transferOf(code: Int): ColourTransfer = when (code) {
        MediaFormat.COLOR_TRANSFER_SDR_VIDEO -> ColourTransfer.SDR
        MediaFormat.COLOR_TRANSFER_HLG -> ColourTransfer.HLG
        MediaFormat.COLOR_TRANSFER_ST2084 -> ColourTransfer.PQ
        else -> ColourTransfer.OTHER
    }
}
