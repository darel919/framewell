package app.framewell.render.effects

internal class EffectRegistry {
    private val byId = linkedMapOf<String, EffectDescription>()

    fun register(description: EffectDescription) {
        val violations = description.contractViolations()
        require(violations.isEmpty()) { violations.joinToString("; ") }
        require(description.id !in byId) { "Effect id is already registered: ${description.id}" }
        byId[description.id] = description
    }

    fun find(id: String): EffectDescription? = byId[id]

    fun all(): List<EffectDescription> = byId.values.toList()

    fun keyframeableParameters(): List<EffectParameter> = all().flatMap { it.parameters }.filter { it.keyframeable }
}
