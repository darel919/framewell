package app.framewell.export

import app.framewell.model.Rate

data class ExportPreset(
    val id: String,
    val label: String,
    val shortEdge: Int,
    val frameRate: Rate,
    val videoMime: String,
    val videoBitrate: Int,
    val videoBitrateRange: IntRange,
    val hdr: Boolean = false,
    val exact: Boolean = false,
    val delivery: DeliveryTarget? = null,
)

data class DeliveryTarget(val id: String, val label: String)
