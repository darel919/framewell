package app.framewell.render.health

import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal data class EffectFault(val clipId: String, val effectId: String, val reason: String)

internal class EffectHealth {
    private val byStage = ConcurrentHashMap<Pair<String, String>, EffectFault>()
    private val published = MutableStateFlow<List<EffectFault>>(emptyList())
    val faultFlow: StateFlow<List<EffectFault>> = published.asStateFlow()

    fun record(clipId: String, effectId: String, reason: String) {
        val fault = EffectFault(clipId, effectId, reason)
        if (byStage.putIfAbsent(clipId to effectId, fault) == null) published.value = byStage.values.toList()
    }

    fun isDisabled(clipId: String, effectId: String): Boolean = byStage.containsKey(clipId to effectId)

    fun faults(): List<EffectFault> = byStage.values.toList()

    companion object {
        val shared = EffectHealth()
    }
}
