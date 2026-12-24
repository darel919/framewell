package app.framewell.export

data class ExportPreset(
    val id: String,
    val label: String,
    val width: Int,
    val height: Int,
    val fps: Int,
    val videoMime: String,
    val videoBitrate: Int,
    val hdr: Boolean = false,
)
