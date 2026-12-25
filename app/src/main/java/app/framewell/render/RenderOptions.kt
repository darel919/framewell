package app.framewell.render

import app.framewell.model.Rate

data class RenderOptions(
    val useProxies: Boolean,
    val heightLimit: Int?,
    val disableEffects: Boolean = false,
    val startUs: Long = 0,
    val endUs: Long? = null,
    val includeAudio: Boolean = true,
    val includeVideo: Boolean = true,
    val exportFrameRate: Rate? = null,
    val awaitDucking: Boolean = true,
)
