package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import kotlin.math.min
import kotlin.math.roundToInt

enum class PreviewScale(val fraction: Float?, @StringRes val labelRes: Int) {
    Auto(null, R.string.viewer_scale_auto),
    Quarter(0.25f, R.string.viewer_scale_quarter),
    Half(0.5f, R.string.viewer_scale_half),
    ThreeQuarters(0.75f, R.string.viewer_scale_three_quarters),
    Full(1f, R.string.viewer_scale_full),
}

enum class PreviewRate(val fps: Int?, @StringRes val labelRes: Int) {
    Timeline(null, R.string.viewer_rate_timeline),
    Fps30(30, R.string.viewer_rate_30),
    Fps24(24, R.string.viewer_rate_24),
    Fps15(15, R.string.viewer_rate_15),
}

data class PreviewSettings(
    val scale: PreviewScale = PreviewScale.Auto,
    val volume: Float = 1f,
    val dimmed: Boolean = false,
    val effectsDisabled: Boolean = false,
    val rate: PreviewRate = PreviewRate.Timeline,
)

internal const val DIM_GAIN = 0.1f
private const val MIN_AUTO_SCALE = 0.25f

fun effectiveVolume(settings: PreviewSettings): Float =
    if (settings.dimmed) settings.volume * DIM_GAIN else settings.volume

private const val UNMEASURED_HEIGHT_CAP = 720

fun previewHeightLimit(
    scale: PreviewScale,
    projectHeight: Int,
    pressureScale: Float,
    deviceCap: Int?,
): Int? {
    val manual = scale.fraction
    if (manual != null) return if (manual >= 1f) null else (projectHeight * manual).roundToInt()
    val pressured = (projectHeight * pressureScale.coerceIn(MIN_AUTO_SCALE, 1f)).roundToInt()
    return min(deviceCap ?: UNMEASURED_HEIGHT_CAP, pressured)
}
