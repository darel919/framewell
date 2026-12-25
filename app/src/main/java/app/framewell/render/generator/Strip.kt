package app.framewell.render.generator

internal class Strip(widths: IntArray, private val colors: IntArray) {
    private val ends = widths.runningReduce { sum, width -> sum + width }.toIntArray()

    init {
        require(widths.size == colors.size) { "Strip needs one colour per width" }
    }

    fun colorAt(position: Int): Int {
        var index = 0
        while (index < ends.lastIndex && position >= ends[index]) index++
        return colors[index]
    }
}
