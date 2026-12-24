package app.framewell.ui.timeline.keyframes

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Transform
import app.framewell.render.visual.Animatable

private val POSITION_RANGE = -1f..1f
private val SCALE_RANGE = 0f..4f
private val ROTATION_RANGE = -360f..360f
private val UNIT_RANGE = 0f..1f

internal class KeyframeGroup(@StringRes val title: Int, val properties: List<Animatable>)

internal val keyframeGroups: List<KeyframeGroup> = listOf(
    KeyframeGroup(R.string.keyframes_group_motion, listOf(Animatable.X, Animatable.Y, Animatable.SCALE, Animatable.ROTATION)),
    KeyframeGroup(R.string.keyframes_group_appearance, listOf(Animatable.OPACITY)),
    KeyframeGroup(
        R.string.keyframes_group_crop,
        listOf(Animatable.CROP_LEFT, Animatable.CROP_TOP, Animatable.CROP_RIGHT, Animatable.CROP_BOTTOM),
    ),
)

@StringRes
internal fun Animatable.labelRes(): Int = when (this) {
    Animatable.X -> R.string.keyframe_prop_x
    Animatable.Y -> R.string.keyframe_prop_y
    Animatable.SCALE -> R.string.keyframe_prop_scale
    Animatable.ROTATION -> R.string.keyframe_prop_rotation
    Animatable.CROP_LEFT -> R.string.keyframe_prop_crop_left
    Animatable.CROP_TOP -> R.string.keyframe_prop_crop_top
    Animatable.CROP_RIGHT -> R.string.keyframe_prop_crop_right
    Animatable.CROP_BOTTOM -> R.string.keyframe_prop_crop_bottom
    Animatable.OPACITY -> R.string.keyframe_prop_opacity
}

internal fun Animatable.range(): ClosedFloatingPointRange<Float> = when (this) {
    Animatable.X, Animatable.Y -> POSITION_RANGE
    Animatable.SCALE -> SCALE_RANGE
    Animatable.ROTATION -> ROTATION_RANGE
    Animatable.CROP_LEFT, Animatable.CROP_TOP, Animatable.CROP_RIGHT, Animatable.CROP_BOTTOM, Animatable.OPACITY -> UNIT_RANGE
}

internal fun Animatable.write(transform: Transform, value: Float): Transform = when (this) {
    Animatable.X -> transform.copy(x = value)
    Animatable.Y -> transform.copy(y = value)
    Animatable.SCALE -> transform.copy(scale = value)
    Animatable.ROTATION -> transform.copy(rotation = value)
    Animatable.CROP_LEFT -> transform.copy(cropLeft = value)
    Animatable.CROP_TOP -> transform.copy(cropTop = value)
    Animatable.CROP_RIGHT -> transform.copy(cropRight = value)
    Animatable.CROP_BOTTOM -> transform.copy(cropBottom = value)
    Animatable.OPACITY -> transform.copy(opacity = value)
}
