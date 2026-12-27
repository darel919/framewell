package app.framewell.ui.viewer

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put
import kotlin.math.abs
import kotlin.math.roundToLong

private const val MICROS_PER_SECOND = 1_000_000.0

fun Clip.covers(timelineUs: Long): Boolean = timelineUs >= startUs && timelineUs < endUs

fun Clip.sourceTimeAt(timelineUs: Long): Long = askCore("reference", "sourceTime") {
    put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), this@sourceTimeAt))
    put("timelineUs", timelineUs.coerceIn(startUs, endUs))
}.jsonPrimitive.long

data class SourceMarks(val inUs: Long? = null, val outUs: Long? = null) {
    fun inOr(): Long = inUs ?: 0L

    fun outOr(durationUs: Long): Long = outUs ?: durationUs

    fun lengthUs(durationUs: Long): Long = outOr(durationUs) - inOr()

    fun withIn(timeUs: Long): SourceMarks = SourceMarks(timeUs, outUs?.takeIf { it > timeUs })

    fun withOut(timeUs: Long): SourceMarks = SourceMarks(inUs?.takeIf { it < timeUs }, timeUs)
}

enum class RangeHandle { In, Out }

class RangeLane(
    private val widthPx: Float,
    private val durationUs: Long,
    private val frameUs: Long,
    private val marks: SourceMarks,
) {
    fun xOf(timeUs: Long): Float =
        if (durationUs <= 0L) 0f else (timeUs.toDouble() / durationUs * widthPx).toFloat()

    fun handleAt(x: Float, reachPx: Float): RangeHandle? {
        val toIn = abs(xOf(marks.inOr()) - x)
        val toOut = abs(xOf(marks.outOr(durationUs)) - x)
        if (minOf(toIn, toOut) > reachPx) return null
        return if (toIn <= toOut) RangeHandle.In else RangeHandle.Out
    }

    fun seekTimeAt(x: Float): Long = snapToFrame(timeAt(x), frameUs).coerceIn(0L, durationUs.coerceAtLeast(0L))

    fun dragTo(handle: RangeHandle, x: Float): SourceMarks {
        val timeUs = snapToFrame(timeAt(x), frameUs)
        return when (handle) {
            RangeHandle.In -> marks.withIn(clampIn(timeUs))
            RangeHandle.Out -> marks.withOut(clampOut(timeUs))
        }
    }

    private fun timeAt(x: Float): Long =
        if (widthPx <= 0f) 0L else (x.coerceIn(0f, widthPx).toDouble() / widthPx * durationUs).toLong()

    private fun clampIn(timeUs: Long): Long =
        timeUs.coerceIn(0L, (marks.outOr(durationUs) - frameUs).coerceAtLeast(0L))

    private fun clampOut(timeUs: Long): Long {
        val earliest = (marks.inOr() + frameUs).coerceAtMost(durationUs)
        return timeUs.coerceIn(earliest, durationUs)
    }
}

fun frameDurationUs(frameRate: Float): Long =
    (MICROS_PER_SECOND / frameRate.coerceAtLeast(1f)).roundToLong()

fun snapToFrame(timeUs: Long, frameUs: Long): Long =
    (timeUs.toDouble() / frameUs).roundToLong() * frameUs
