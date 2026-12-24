package app.framewell.ui.time

import android.text.format.DateUtils
import java.math.BigDecimal
import java.math.RoundingMode
import kotlin.math.roundToLong

private const val MICROS_PER_SECOND = 1_000_000f
private const val MICROS_PER_SECOND_LONG = 1_000_000L
private val MAX_TIMING_US = BigDecimal("86400000000")

fun formatElapsed(seconds: Long): String = DateUtils.formatElapsedTime(seconds)

fun formatUs(us: Long): String = formatElapsed(us / MICROS_PER_SECOND_LONG)

fun usToSeconds(us: Long): Float = us / MICROS_PER_SECOND

fun fractionOfDuration(us: Long, durationUs: Long): Float =
    if (durationUs <= 0L) 0f else (us.toFloat() / durationUs).coerceIn(0f, 1f)

fun secondsToUs(seconds: Float): Long = (seconds * MICROS_PER_SECOND).roundToLong()

fun usToSecondsText(us: Long): String = BigDecimal.valueOf(us, 6).stripTrailingZeros().toPlainString()

fun secondsTextToUs(text: String): Long? {
    val micros = text.replace(',', '.').toBigDecimalOrNull()?.movePointRight(6) ?: return null
    if (micros.signum() < 0 || micros > MAX_TIMING_US) return null
    return micros.setScale(0, RoundingMode.HALF_UP).toLong()
}
