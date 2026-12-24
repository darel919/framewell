package app.framewell.color.autocorrect

internal data class ColorCorrection(val lift: List<Float>, val gamma: List<Float>, val gain: List<Float>) {
    fun scaled(strength: Float): ColorCorrection {
        val amount = strength.coerceIn(0f, 1f)
        return ColorCorrection(
            lift = lift.map { it * amount },
            gamma = gamma.map { 1f + (it - 1f) * amount },
            gain = gain.map { 1f + (it - 1f) * amount },
        )
    }

    companion object {
        private const val CHANNELS = 3

        fun of(balance: WhiteBalance, levels: Levels): ColorCorrection {
            val black = levels.black
            val span = levels.white - black
            return ColorCorrection(
                lift = balance.channels.map { -black / (it - black) },
                gamma = List(CHANNELS) { levels.gamma },
                gain = balance.channels.map { (it - black) / span },
            )
        }
    }
}
