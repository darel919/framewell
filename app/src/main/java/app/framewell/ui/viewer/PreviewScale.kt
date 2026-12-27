package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponse
import kotlin.math.min
import kotlin.math.roundToInt

enum class PreviewScale(val fraction: Float?, @StringRes val labelRes: Int) {
    Auto(null, R.string.viewer_scale_auto),
    Quarter(0.25f, R.string.viewer_scale_quarter),
    Half(0.5f, R.string.viewer_scale_half),
    ThreeQuarters(0.75f, R.string.viewer_scale_three_quarters),
    Full(1f, R.string.viewer_scale_full),
}

data class PreviewSettings(
    val scale: PreviewScale = PreviewScale.Auto,
    val volume: Float = 1f,
    val dimmed: Boolean = false,
    val effectsDisabled: Boolean = false,
    val referenceRoute: Boolean = false,
    val previewFrameRate: Float? = null,
)

internal const val DIM_GAIN = 0.1f
private const val MIN_AUTO_SCALE = 0.25f

fun effectiveVolume(settings: PreviewSettings): Float =
    if (settings.dimmed) settings.volume * DIM_GAIN else settings.volume

fun effectivePreviewRate(settings: PreviewSettings, timelineFps: Float): Float =
    settings.previewFrameRate ?: timelineFps

fun validPreviewRate(fps: Float?): Float? = fps?.takeIf { it.isFinite() && it > 0f }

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

internal fun previewPressureScale(pressure: Pressure, active: Set<PressureResponse>): Float =
    if (pressure.level != PressureLevel.Nominal || PressureResponse.LowerPreviewStep in active) pressure.previewScale else 1f
