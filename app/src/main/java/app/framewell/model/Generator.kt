package app.framewell.model

import kotlinx.serialization.Serializable

@Serializable
enum class GeneratorPattern { colorBars75, colorBars100, grayRamp, pluge, solid }

@Serializable
data class Generator(
    val pattern: GeneratorPattern = GeneratorPattern.colorBars75,
    val colorArgb: Long = 0xFF808080,
)
