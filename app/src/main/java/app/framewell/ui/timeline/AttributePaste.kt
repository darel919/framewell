package app.framewell.ui.timeline

import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.ConformMode
import app.framewell.model.Keyframe
import app.framewell.model.Project
import app.framewell.render.visual.Animatable
import app.framewell.ui.timeline.keyframes.write

internal fun attributePasteCommands(
    project: Project,
    targetIds: Set<String>,
    source: Clip,
    groups: Set<AttributeGroup>,
): List<Command> = unlockedClips(project, targetIds).flatMap { target -> pasteCommands(target, source, groups) }

private fun pasteCommands(target: Clip, source: Clip, groups: Set<AttributeGroup>): List<Command> {
    val pasted = groups.fold(target) { clip, group -> clip.withGroup(source, group) }
    val update: List<Command> = if (pasted == target) emptyList() else listOf(Command.UpdateClip(pasted))
    val speed: List<Command> = if (AttributeGroup.Speed in groups && speedPastes(source, target)) {
        listOf(Command.SetSpeed(target.id, source.speed))
    } else {
        emptyList()
    }
    return update + speed
}

private fun Clip.withGroup(source: Clip, group: AttributeGroup): Clip = when (group) {
    is AttributeGroup.Keyframes -> withKeyframes(source, group.group.properties)
    AttributeGroup.Color -> copy(color = source.color)
    AttributeGroup.Lut -> copy(lutPath = source.lutPath, lutIntensity = source.lutIntensity)
    AttributeGroup.Grain -> copy(filmGrain = source.filmGrain)
    AttributeGroup.Speed -> this
    AttributeGroup.Audio -> copy(gainDb = source.gainDb, pan = source.pan, audioEffects = source.audioEffects)
}

private fun Clip.withKeyframes(source: Clip, properties: List<Animatable>): Clip = properties.fold(this) { clip, property ->
    clip.copy(
        transform = property.write(clip.transform, property.read(source.transform)),
        keyframes = clip.keyframes.withTrack(property.key, source.keyframes[property.key]),
    )
}

private fun Map<String, List<Keyframe>>.withTrack(key: String, frames: List<Keyframe>?): Map<String, List<Keyframe>> =
    if (frames == null || frames.isEmpty()) this - key else this + (key to frames)

private fun speedPastes(source: Clip, target: Clip): Boolean =
    source.isRealtimeMedia() && target.isRealtimeMedia() && source.speed != target.speed

private fun Clip.isRealtimeMedia(): Boolean = kind == ClipKind.media && conformMode == ConformMode.realTime
