package app.framewell.model

import kotlinx.serialization.Serializable

@Serializable
data class Rate(val num: Int = 0, val den: Int = 1) {
    fun sameAs(other: Rate): Boolean = num.toLong() * other.den == other.num.toLong() * den

    fun perSecond(): Double = num.toDouble() / den

    companion object {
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
