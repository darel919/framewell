package app.framewell.render.effects

internal fun EffectDescription.contractViolations(): List<String> = buildList {
    if (id.isBlank()) add("effect id is blank")
    if (version < 1) add("$id: version must be at least 1")
    if (parameters.map { it.id }.distinct().size != parameters.size) add("$id: duplicate parameter id")
    parameters.forEach { addAll(it.contractViolations(id)) }
}

private fun EffectParameter.contractViolations(effectId: String): List<String> = buildList {
    val owner = "$effectId.$id"
    if (id.isBlank()) add("$effectId: parameter id is blank")
    if (label.isBlank()) add("$owner: label is blank")
    if (range.start > range.endInclusive) add("$owner: range is empty")
    if (!(step > 0f)) add("$owner: step must be positive")
    if (default !in range) add("$owner: default is outside the range")
}
