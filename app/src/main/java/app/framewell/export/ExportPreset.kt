package app.framewell.export

import app.framewell.model.Rate

enum class PresetKind { Generic, Delivery, Custom }

data class ExportPreset(
    val id: String,
    val kind: PresetKind,
    val codec: String,
    val shortEdge: Int,
    val frameRate: Rate,
    val videoMime: String,
    val videoBitrate: Int,
    val videoBitrateRange: IntRange,
    val hdr: Boolean = false,
    val exact: Boolean = false,
    val delivery: String? = null,
) {
    val label: String
        get() = PresetLabels.of(this)
}
