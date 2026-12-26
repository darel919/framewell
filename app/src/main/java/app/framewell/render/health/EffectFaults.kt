package app.framewell.render.health

import android.util.Log
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.render.timeline.modelJson
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class EffectFaults(private val clip: Clip) {
    private val disabled: MutableSet<String> =
        if (reports.value == 0) mutableSetOf() else faultedStages(clip).toMutableSet()

    fun <T> guard(stage: String, block: () -> T): T? {
        if (stage in disabled) return null
        return try {
            block()
        } catch (failure: Exception) {
            disable(stage, failure)
            null
        }
    }

    private fun disable(stage: String, failure: Exception) {
        disabled += stage
        val reason = recordFault(clip, stage, failure) ?: return
        Log.w(TAG, "Effect stage $stage is off for clip ${clip.id}: $reason", failure)
        notifyFault()
    }

    companion object {
        private const val TAG = "EffectFaults"
        private val reports = MutableStateFlow(0)
        val reportCount: StateFlow<Int> = reports.asStateFlow()

        fun notifyFault() {
            reports.update { it + 1 }
        }
    }
}

private fun faultedStages(clip: Clip): Set<String> =
    askCore("playback", "faultedStages") {
        put("clip", modelJson(Clip.serializer(), clip))
    }.jsonArray.map { it.jsonPrimitive.content }.toSet()

private fun recordFault(clip: Clip, stage: String, failure: Exception): String? {
    val reply = askCore("playback", "recordFault") {
        put("clip", modelJson(Clip.serializer(), clip))
        put("stage", stage)
        put("message", failure.message)
        put("kind", failure::class.java.simpleName)
    }
    return if (reply is JsonNull) null else reply.jsonPrimitive.content
}
