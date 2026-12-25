package app.framewell.ui.timeline.keyframes

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable

private const val LINEAR_HANDLE = 1f / 3f

internal const val EASING_BEZIER = "bezier"
internal const val EASING_HOLD = "hold"

data class EaseHandles(val outX: Float, val outY: Float, val inX: Float, val inY: Float) {
    companion object {
        val Linear = EaseHandles(LINEAR_HANDLE, LINEAR_HANDLE, 1f - LINEAR_HANDLE, 1f - LINEAR_HANDLE)
        val EaseIn = EaseHandles(0.42f, 0f, 1f, 1f)
        val EaseOut = EaseHandles(0f, 0f, 0.58f, 1f)
        val EaseInOut = EaseHandles(0.42f, 0f, 0.58f, 1f)
    }
}

internal fun Clip.keysOf(property: Animatable): List<Keyframe> = keyframes[property.key].orEmpty()

internal fun Clip.withKeys(property: Animatable, keys: List<Keyframe>): Clip =
    copy(keyframes = if (keys.isEmpty()) keyframes - property.key else keyframes + (property.key to keys))

internal fun List<Keyframe>.withKey(key: Keyframe): List<Keyframe> =
    filter { it.timeUs != key.timeUs }.plus(key).sortedBy { it.timeUs }

internal fun List<Keyframe>.without(index: Int): List<Keyframe> = filterIndexed { i, _ -> i != index }

internal fun List<Keyframe>.updated(index: Int, transform: (Keyframe) -> Keyframe): List<Keyframe> =
    mapIndexed { i, key -> if (i == index) transform(key) else key }

internal fun List<Keyframe>.moved(index: Int, timeUs: Long): List<Keyframe> =
    without(index).withKey(this[index].copy(timeUs = timeUs))

internal fun List<Keyframe>.easeOf(index: Int): EaseHandles? {
    val from = getOrNull(index) ?: return null
    val to = getOrNull(index + 1) ?: return null
    return EaseHandles(from.outX, from.outY, to.inX, to.inY)
}

internal fun Keyframe.holds(): Boolean = outEasing == EASING_HOLD

internal fun List<Keyframe>.segmentStarts(indices: Collection<Int>): Set<Int> =
    indices.filterTo(linkedSetOf()) { it in 0 until lastIndex }

internal fun List<Keyframe>.withEase(indices: Collection<Int>, handles: EaseHandles): List<Keyframe> {
    val starts = segmentStarts(indices)
    return mapIndexed { i, key ->
        var next = key
        if (i in starts) next = next.copy(outX = handles.outX, outY = handles.outY, outEasing = EASING_BEZIER)
        if (i - 1 in starts) next = next.copy(inX = handles.inX, inY = handles.inY)
        next
    }
}

internal fun List<Keyframe>.withHold(indices: Collection<Int>): List<Keyframe> {
    val starts = segmentStarts(indices)
    return mapIndexed { i, key -> if (i in starts) key.copy(outEasing = EASING_HOLD) else key }
}

internal fun newKeyframe(timeUs: Long, value: Float): Keyframe = Keyframe(
    timeUs = timeUs,
    value = value,
    outX = LINEAR_HANDLE,
    outY = LINEAR_HANDLE,
    inX = 1f - LINEAR_HANDLE,
    inY = 1f - LINEAR_HANDLE,
)

internal fun EditorViewModel.editKeys(clipId: String, property: Animatable, edit: (List<Keyframe>) -> List<Keyframe>) {
    val clip = state.value.view.clipById(clipId) ?: return
    apply(Command.UpdateClip(clip.withKeys(property, edit(clip.keysOf(property)))))
}
