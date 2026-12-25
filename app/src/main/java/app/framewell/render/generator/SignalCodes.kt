package app.framewell.render.generator

internal object SignalCodes {
    const val FULL_CODE = 255
    private const val PERCENT_SCALE = 100
    private const val CHANNEL_MASK = 0x00FF_FFFF
    private val opaque = 0xFF shl 24

    fun percentCode(percent: Int): Int = (FULL_CODE * percent + PERCENT_SCALE / 2) / PERCENT_SCALE

    fun ramp(position: Int, start: Int, end: Int): Int {
        if (end - start <= 1) return 0
        val last = end - start - 1
        return (FULL_CODE * (position - start) + last / 2) / last
    }

    fun gray(code: Int): Int = pack(code, code, code)

    fun grayPercent(percent: Int): Int = gray(percentCode(percent))

    fun scaled(code: Int, red: Int, green: Int, blue: Int): Int = pack(red * code, green * code, blue * code)

    fun opaqueRgb(argb: Int): Int = opaque or (argb and CHANNEL_MASK)

    private fun pack(red: Int, green: Int, blue: Int): Int = opaque or (red shl 16) or (green shl 8) or blue
}
