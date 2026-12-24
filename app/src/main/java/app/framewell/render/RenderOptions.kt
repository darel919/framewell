package app.framewell.render

data class RenderOptions(
    val useProxies: Boolean,
    val heightLimit: Int?,
    val disableEffects: Boolean = false,
    val startUs: Long = 0,
    val endUs: Long? = null,
    val includeAudio: Boolean = true,
    val includeVideo: Boolean = true,
    val previewFps: Int? = null,
    val exportFrameRate: Int? = null,
    val awaitDucking: Boolean = true,
)
