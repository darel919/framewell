package app.framewell.export

data class ExportPreset(
    val id: String,
    val label: String,
    val shortEdge: Int,
    val fps: Int,
    val videoMime: String,
    val videoBitrate: Int,
    val videoBitrateRange: IntRange,
    val hdr: Boolean = false,
    val exact: Boolean = false,
    val delivery: DeliveryTarget? = null,
)

data class DeliveryTarget(val id: String, val label: String) {
    fun matchesAspect(width: Int, height: Int): Boolean = width * PORTRAIT_HEIGHT == height * PORTRAIT_WIDTH

    private companion object {
        const val PORTRAIT_WIDTH = 9
        const val PORTRAIT_HEIGHT = 16
    }
}
