package app.framewell.render.effects

internal data class ControlSpec(
    val parameterId: String,
    val label: String,
    val range: ClosedFloatingPointRange<Float>,
    val step: Float,
    val keyframeable: Boolean,
)

internal fun inspectorSchema(description: EffectDescription): List<ControlSpec> =
    description.parameters.map { parameter ->
        ControlSpec(parameter.id, parameter.label, parameter.range, parameter.step, parameter.keyframeable)
    }

internal fun inspectorSchema(registry: EffectRegistry): Map<String, List<ControlSpec>> =
    registry.all().associate { it.id to inspectorSchema(it) }
