package app.framewell.render.visual

import app.framewell.model.Keyframe
import app.framewell.model.Transform
import app.framewell.render.effects.EffectParameter
import app.framewell.render.effects.builtin.cropBottomParameter
import app.framewell.render.effects.builtin.cropLeftParameter
import app.framewell.render.effects.builtin.cropRightParameter
import app.framewell.render.effects.builtin.cropTopParameter
import app.framewell.render.effects.builtin.opacityParameter
import app.framewell.render.effects.builtin.rotationParameter
import app.framewell.render.effects.builtin.scaleParameter
import app.framewell.render.effects.builtin.xParameter
import app.framewell.render.effects.builtin.yParameter

internal enum class Animatable(private val parameter: EffectParameter, val read: (Transform) -> Float) {
    X(xParameter, Transform::x),
    Y(yParameter, Transform::y),
    SCALE(scaleParameter, Transform::scale),
    ROTATION(rotationParameter, Transform::rotation),
    CROP_LEFT(cropLeftParameter, Transform::cropLeft),
    CROP_TOP(cropTopParameter, Transform::cropTop),
    CROP_RIGHT(cropRightParameter, Transform::cropRight),
    CROP_BOTTOM(cropBottomParameter, Transform::cropBottom),
    OPACITY(opacityParameter, Transform::opacity),
    ;

    val key: String get() = parameter.id
}

internal operator fun FloatArray.get(animatable: Animatable): Float = this[animatable.ordinal]

internal class Motion(transform: Transform, keyframes: Map<String, List<Keyframe>>) {
    private val base = FloatArray(Animatable.entries.size) { Animatable.entries[it].read(transform) }
    private val tables: List<KeyframeTable?> = Animatable.entries.map { animatable ->
        keyframes[animatable.key]?.takeIf { it.isNotEmpty() }?.let { KeyframeTable(it, base[animatable.ordinal]) }
    }

    fun valuesAt(clipTimeUs: Long): FloatArray =
        FloatArray(base.size) { index -> tables[index]?.valueAt(clipTimeUs) ?: base[index] }
}
