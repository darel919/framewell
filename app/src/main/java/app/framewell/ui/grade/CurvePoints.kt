package app.framewell.ui.grade

internal data class CurvePoint(val x: Float, val y: Float)

private val IDENTITY_CURVE = listOf(CurvePoint(0f, 0f), CurvePoint(1f, 1f))

internal fun List<List<Float>>.toCurvePoints(): List<CurvePoint> =
    if (isEmpty()) IDENTITY_CURVE else map { CurvePoint(it[0], it[1]) }

internal fun List<CurvePoint>.toCurveModel(): List<List<Float>> =
    if (all { it.x == it.y }) emptyList() else map { listOf(it.x, it.y) }

internal fun List<CurvePoint>.withPoint(x: Float, y: Float): List<CurvePoint> =
    (this + CurvePoint(x.coerceIn(0f, 1f), y.coerceIn(0f, 1f))).sortedBy { it.x }

internal fun List<CurvePoint>.moved(index: Int, x: Float, y: Float): List<CurvePoint> {
    val isEndpoint = index == 0 || index == lastIndex
    val left = getOrNull(index - 1)?.x ?: 0f
    val right = getOrNull(index + 1)?.x ?: 1f
    val nextX = if (isEndpoint) this[index].x else x.coerceIn(left, right)
    val nextY = y.coerceIn(0f, 1f)
    return mapIndexed { i, point -> if (i == index) CurvePoint(nextX, nextY) else point }
}

internal fun List<CurvePoint>.removed(index: Int): List<CurvePoint> = filterIndexed { i, _ -> i != index }

internal fun List<CurvePoint>.isInterior(index: Int): Boolean = index in 1 until lastIndex
