package app.framewell.render.health

import app.framewell.model.Clip
import app.framewell.model.ColorGrade
import app.framewell.model.Transform
import app.framewell.render.effects.builtin.chromaKeyEffect
import app.framewell.render.effects.builtin.curveEffect
import app.framewell.render.effects.builtin.fadeEffect
import app.framewell.render.effects.builtin.geometryEffect
import app.framewell.render.effects.builtin.gradeEffect
import app.framewell.render.effects.builtin.grainEffect
import app.framewell.render.effects.builtin.lutEffect
import app.framewell.render.effects.builtin.maskEffect
import app.framewell.render.effects.builtin.opacityEffect
import app.framewell.render.effects.builtin.transitionEffect
import app.framewell.render.visual.Animatable

private class EffectUsage(val id: String, val isUsedBy: (Clip) -> Boolean)

private val effectUsages = listOf(
    EffectUsage(gradeEffect.id) { it.color.copy(curve = emptyList()) != ColorGrade() },
    EffectUsage(curveEffect.id) { it.color.curve.isNotEmpty() },
    EffectUsage(lutEffect.id) { it.lutPath != null },
    EffectUsage(chromaKeyEffect.id) { it.chromaKey != null },
    EffectUsage(maskEffect.id) { it.mask != null },
    EffectUsage(grainEffect.id) { it.filmGrain != null },
    EffectUsage(geometryEffect.id) { it.transform.copy(opacity = 1f) != Transform() || it.animatesGeometry() },
    EffectUsage(opacityEffect.id) { it.transform.opacity != 1f || it.animates(Animatable.OPACITY.key) },
    EffectUsage(fadeEffect.id) { it.fadeInUs > 0 || it.fadeOutUs > 0 },
    EffectUsage(transitionEffect.id) { it.transitionIn != null || it.transitionOut != null },
)

internal fun unavailableEffects(
    clip: Clip,
    fallbackActive: Boolean,
    adjustmentLayersAbove: List<Clip> = emptyList(),
): List<String> {
    if (!fallbackActive) return emptyList()
    val covered = listOf(clip) + adjustmentLayersAbove
    return effectUsages.filter { usage -> covered.any(usage.isUsedBy) }.map { it.id }
}

private fun Clip.animates(key: String): Boolean = keyframes[key].orEmpty().isNotEmpty()

private fun Clip.animatesGeometry(): Boolean =
    keyframes.any { (key, frames) -> key != Animatable.OPACITY.key && frames.isNotEmpty() }
