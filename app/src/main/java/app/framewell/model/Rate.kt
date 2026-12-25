package app.framewell.model

import java.util.Locale
import kotlinx.serialization.Serializable

@Serializable
data class Rate(val num: Int = 0, val den: Int = 1) {
    fun sameAs(other: Rate): Boolean = num.toLong() * other.den == other.num.toLong() * den

    fun perSecond(): Double = num.toDouble() / den

    val isWhole: Boolean get() = num % den == 0

    val nominal: Int get() = (num + den / 2) / den

    val label: String get() = if (isWhole) nominal.toString() else "%.2f".format(Locale.ROOT, perSecond())

    fun timeUs(index: Long): Long = index * MICROS_PER_SECOND * den / num

    fun indexAtOrAfter(timeUs: Long): Long {
        val scale = MICROS_PER_SECOND * den
        return (timeUs * num + scale - 1) / scale
    }

    companion object {
        private const val MICROS_PER_SECOND = 1_000_000L

        fun whole(framesPerSecond: Int): Rate = Rate(framesPerSecond, 1)

        val CommonRates: List<Rate> = listOf(
            Rate(24000, 1001),
            Rate(24, 1),
            Rate(25, 1),
            Rate(30000, 1001),
            Rate(30, 1),
            Rate(50, 1),
            Rate(60000, 1001),
            Rate(60, 1),
        )
    }
}
