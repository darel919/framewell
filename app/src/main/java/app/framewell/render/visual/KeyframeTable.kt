package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Keyframe
import java.util.concurrent.ConcurrentHashMap
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

private const val STEP_US = 8_333L
private const val MAX_STEPS_PER_SEGMENT = 240L

internal class KeyframeTable(keys: List<Keyframe>, private val default: Float) {
    private val keys = keys.sortedBy { it.timeUs }
    private val encodedKeys = CoreJson.format.encodeToJsonElement(ListSerializer(Keyframe.serializer()), this.keys)
    private val times = LongArray(this.keys.size) { this.keys[it].timeUs }
    private val segments = ConcurrentHashMap<Int, Segment>()

    fun valueAt(clipTimeUs: Long): Float {
        val found = times.binarySearch(clipTimeUs)
        val index = if (found >= 0) found else -found - 2
        if (index < 0) return segmentFor(0).valueAt(times.first())
        return segmentFor(index).valueAt(clipTimeUs)
    }

    private fun segmentFor(index: Int): Segment = segments.getOrPut(index) { sample(index) }

    private fun sample(index: Int): Segment {
        val start = times[index]
        val span = if (index == times.lastIndex) 0L else (times[index + 1] - 1 - start).coerceAtLeast(0L)
        val steps = ((span + STEP_US - 1) / STEP_US).coerceAtMost(MAX_STEPS_PER_SEGMENT)
        val step = if (steps == 0L) 1.0 else span.toDouble() / steps
        return Segment(start, step, series(start, step, steps.toInt() + 1))
    }

    private fun series(fromUs: Long, stepUs: Double, count: Int): FloatArray {
        val request = buildJsonObject {
            put("type", "keyframeSeries")
            put("keys", encodedKeys)
            put("startUs", fromUs)
            put("stepUs", stepUs.toLong().coerceAtLeast(1L))
            put("count", count)
            put("default", default)
        }
        val result = CoreJson.unwrap(NativeCore.call(request.toString())).jsonArray
        return FloatArray(result.size) { result[it].jsonPrimitive.float }
    }

    private class Segment(private val startUs: Long, stepUs: Double, private val values: FloatArray) {
        private val stepUs = stepUs.toLong().coerceAtLeast(1L)

        fun valueAt(timeUs: Long): Float {
            val position = ((timeUs - startUs).toDouble() / stepUs).coerceIn(0.0, (values.size - 1).toDouble())
            val index = position.toInt()
            val next = minOf(index + 1, values.size - 1)
            return values[index] + (values[next] - values[index]) * (position - index).toFloat()
        }
    }
}
