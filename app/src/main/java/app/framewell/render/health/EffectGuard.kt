package app.framewell.render.health

import app.framewell.engine.askCore
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun <T> guardEffect(health: EffectHealth, clipId: String, effectId: String, stage: () -> T): T? {
    if (health.isDisabled(clipId, effectId)) return null
    return try {
        stage()
    } catch (failure: Exception) {
        health.record(clipId, effectId, faultReason(failure))
        null
    }
}

private fun faultReason(failure: Exception): String = askCore("playback", "faultReason") {
    put("message", failure.message)
    put("kind", failure::class.java.simpleName)
}.jsonPrimitive.content
