package app.framewell.export

internal object PresetLabels {
    private val deliveryNames = mapOf(
        "instagram-reels-v1" to "Instagram Reels v1",
        "instagram-stories-v1" to "Instagram Stories v1",
        "tiktok-v1" to "TikTok v1",
    )

    fun of(preset: ExportPreset): String = when (preset.kind) {
        PresetKind.Generic -> generic(preset)
        PresetKind.Delivery -> delivery(preset)
        PresetKind.Custom -> "Custom ${codecName(preset.codec)} 8-bit ${preset.shortEdge} px ${preset.frameRate.label} fps"
    }

    private fun generic(preset: ExportPreset): String {
        val codec = codecName(preset.codec)
        val name = if (preset.hdr) "$codec 10-bit HDR" else "$codec 8-bit"
        return "$name ${resolutionName(preset.shortEdge)} ${preset.frameRate.label} fps"
    }

    private fun delivery(preset: ExportPreset): String {
        val target = preset.delivery.orEmpty()
        return "${deliveryNames[target] ?: target} 8-bit ${preset.shortEdge}p ${preset.frameRate.label} fps"
    }

    private fun codecName(codec: String): String = when (codec) {
        "hevc" -> "HEVC"
        "av1" -> "AV1"
        else -> "H.264"
    }

    private fun resolutionName(shortEdge: Int): String = if (shortEdge == 2160) "4K" else "${shortEdge}p"
}
