package app.framewell.render.effects.builtin

import app.framewell.render.effects.EffectDescription
import app.framewell.render.effects.EffectRegistry

internal object BuiltInEffects {
    val descriptions: List<EffectDescription> = listOf(
        geometryEffect,
        opacityEffect,
        chromaKeyEffect,
        gradeEffect,
        curveEffect,
        lutEffect,
        maskEffect,
        grainEffect,
        fadeEffect,
        transitionEffect,
    )

    fun registry(): EffectRegistry = EffectRegistry().also { registry ->
        descriptions.forEach { registry.register(it) }
    }
}
