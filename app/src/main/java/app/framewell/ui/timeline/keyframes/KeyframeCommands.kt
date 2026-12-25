package app.framewell.ui.timeline.keyframes

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable

internal fun EditorViewModel.toggleAnimation(clipId: String, property: Animatable, clipTimeUs: Long) {
    val clip = state.value.view.clipById(clipId) ?: return
    val next = if (clip.keysOf(property).isEmpty()) {
        clip.withKeys(property, listOf(newKeyframe(clipTimeUs, property.read(clip.transform))))
    } else {
        clip.bakedAt(property, clip.valueAt(property, clipTimeUs))
    }
    apply(Command.UpdateClip(next))
}

internal fun EditorViewModel.toggleKeyAtPlayhead(clipId: String, property: Animatable, clipTimeUs: Long, frameUs: Long) {
    val clip = state.value.view.clipById(clipId) ?: return
    val keys = clip.keysOf(property)
    val index = keys.indexNear(clipTimeUs, frameUs / 2)
    val next = if (index != null) {
        clip.withoutKey(property, index)
    } else {
        clip.withKeys(property, keys.withKey(newKeyframe(clipTimeUs, clip.valueAt(property, clipTimeUs))))
    }
    apply(Command.UpdateClip(next))
}

internal fun EditorViewModel.setValueAtPlayhead(
    clipId: String,
    property: Animatable,
    clipTimeUs: Long,
    frameUs: Long,
    value: Float,
) {
    val clip = state.value.view.clipById(clipId) ?: return
    val keys = clip.keysOf(property)
    val next = if (keys.isEmpty()) {
        clip.copy(transform = property.write(clip.transform, value))
    } else {
        clip.withKeys(property, keys.upsertAt(clipTimeUs, frameUs / 2, value))
    }
    apply(Command.UpdateClip(next))
}

internal fun EditorViewModel.moveKey(clipId: String, property: Animatable, index: Int, timeUs: Long) {
    editKeys(clipId, property) { keys -> if (index in keys.indices) keys.moved(index, timeUs) else keys }
}

internal fun EditorViewModel.deleteKey(clipId: String, property: Animatable, index: Int) {
    val clip = state.value.view.clipById(clipId) ?: return
    apply(Command.UpdateClip(clip.withoutKey(property, index)))
}

internal fun EditorViewModel.setEase(clipId: String, property: Animatable, indices: Collection<Int>, handles: EaseHandles) {
    editKeys(clipId, property) { it.withEase(indices, handles) }
}

internal fun EditorViewModel.setHold(clipId: String, property: Animatable, indices: Collection<Int>) {
    editKeys(clipId, property) { it.withHold(indices) }
}

private fun List<Keyframe>.upsertAt(timeUs: Long, toleranceUs: Long, value: Float): List<Keyframe> {
    val index = indexNear(timeUs, toleranceUs) ?: return withKey(newKeyframe(timeUs, value))
    return updated(index) { it.copy(value = value) }
}

private fun Clip.withoutKey(property: Animatable, index: Int): Clip {
    val keys = keysOf(property)
    return if (keys.size <= 1) {
        bakedAt(property, keys.firstOrNull()?.value ?: property.read(transform))
    } else {
        withKeys(property, keys.without(index))
    }
}

private fun Clip.bakedAt(property: Animatable, value: Float): Clip =
    copy(transform = property.write(transform, value)).withKeys(property, emptyList())
