package app.framewell.render.visual

import app.framewell.model.Keyframe
import app.framewell.model.Transform

internal enum class Animatable(val key: String, val read: (Transform) -> Float) {
    X("x", Transform::x),
    Y("y", Transform::y),
    SCALE("scale", Transform::scale),
    ROTATION("rotation", Transform::rotation),
    CROP_LEFT("cropLeft", Transform::cropLeft),
    CROP_TOP("cropTop", Transform::cropTop),
    CROP_RIGHT("cropRight", Transform::cropRight),
    CROP_BOTTOM("cropBottom", Transform::cropBottom),
    OPACITY("opacity", Transform::opacity),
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
