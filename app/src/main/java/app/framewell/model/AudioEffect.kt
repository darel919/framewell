package app.framewell.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
sealed interface AudioEffect {
    @Serializable @SerialName("eq")
    data class Eq(val lowDb: Float = 0f, val midDb: Float = 0f, val highDb: Float = 0f) : AudioEffect

    @Serializable @SerialName("compressor")
    data class Compressor(
        val thresholdDb: Float = -18f,
        val ratio: Float = 3f,
        val attackMs: Float = 10f,
        val releaseMs: Float = 120f,
        val makeupDb: Float = 0f,
    ) : AudioEffect

    @Serializable @SerialName("reverb")
    data class Reverb(val room: Float = 0.5f, val mix: Float = 0.25f) : AudioEffect

    @Serializable @SerialName("delay")
    data class Delay(val timeMs: Float = 250f, val feedback: Float = 0.3f, val mix: Float = 0.25f) : AudioEffect

    @Serializable @SerialName("chorus")
    data class Chorus(val rateHz: Float = 1.2f, val depthMs: Float = 6f, val mix: Float = 0.4f) : AudioEffect

    @Serializable @SerialName("flanger")
    data class Flanger(val rateHz: Float = 0.4f, val depthMs: Float = 2f, val feedback: Float = 0.4f, val mix: Float = 0.5f) : AudioEffect

    @Serializable @SerialName("distortion")
    data class Distortion(val drive: Float = 4f, val mix: Float = 0.5f) : AudioEffect

    @Serializable @SerialName("denoise")
    data class Denoise(val tonalHz: Float = 50f, val rumbleCutoffHz: Float = 80f) : AudioEffect

    @Serializable @SerialName("limiter")
    data class Limiter(val ceilingDb: Float = -1f, val releaseMs: Float = 50f) : AudioEffect

    @Serializable @SerialName("stereoWidth")
    data class StereoWidth(val width: Float = 1f) : AudioEffect
}
