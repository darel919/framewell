package app.framewell.export

import app.framewell.model.Rate
import kotlinx.serialization.Serializable

@Serializable
internal data class PresetWire(
    val id: String,
    val kind: String,
    val codec: String,
    val shortEdge: Int,
    val frameRate: Rate,
    val videoMime: String,
    val videoBitrate: Int,
    val videoBitrateRange: BitrateRangeWire,
    val hdr: Boolean,
    val exact: Boolean,
    val delivery: String? = null,
) {
    fun toPreset(): ExportPreset = ExportPreset(
        id = id,
        kind = presetKind(kind),
        codec = codec,
        shortEdge = shortEdge,
        frameRate = frameRate,
        videoMime = videoMime,
        videoBitrate = videoBitrate,
        videoBitrateRange = videoBitrateRange.min..videoBitrateRange.max,
        hdr = hdr,
        exact = exact,
        delivery = delivery,
    )
}

@Serializable
internal data class BitrateRangeWire(val min: Int, val max: Int)

private fun presetKind(wire: String): PresetKind = when (wire) {
    "generic" -> PresetKind.Generic
    "delivery" -> PresetKind.Delivery
    "custom" -> PresetKind.Custom
    else -> error("Unknown export preset kind: $wire")
}
