package app.framewell.render.visual

import java.nio.ByteBuffer

internal class CurveTable(val texels: Texels) {
    val rgba: ByteBuffer get() = texels.rgba8

    companion object {
        const val WIDTH = ColorNative.CURVE_SAMPLES

        fun from(points: List<List<Float>>): CurveTable? {
            if (points.size < 2) return null
            return CurveTable(ColorNative.curveTexels(points))
        }
    }
}
