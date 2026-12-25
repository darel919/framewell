package app.framewell.render.health

internal fun <T> guardEffect(health: EffectHealth, clipId: String, effectId: String, stage: () -> T): T? {
    if (health.isDisabled(clipId, effectId)) return null
    return try {
        stage()
    } catch (failure: Exception) {
        health.record(clipId, effectId, reasonOf(failure))
        null
    }
}

private fun reasonOf(failure: Exception): String =
    failure.message?.takeIf { it.isNotBlank() } ?: failure::class.java.simpleName
