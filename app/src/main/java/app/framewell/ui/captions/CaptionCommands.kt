package app.framewell.ui.captions

import app.framewell.engine.CaptionClipView
import app.framewell.engine.CaptionPlan
import app.framewell.engine.CaptionTrackView
import app.framewell.engine.Command
import app.framewell.engine.SubtitleCue
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Project
import app.framewell.model.TrackKind
import java.util.UUID

internal fun captionClips(project: Project): List<Clip> = project.tracks
    .filter { it.kind == TrackKind.video }
    .flatMap { track -> track.clips.filter { it.kind == ClipKind.caption } }
    .sortedBy { it.startUs }

internal fun captionTracks(project: Project): List<CaptionTrackView> = project.tracks
    .filter { it.kind == TrackKind.video }
    .map { track ->
        CaptionTrackView(
            id = track.id,
            name = track.name,
            locked = track.locked,
            clips = track.clips.map { CaptionClipView(it.id, it.kind == ClipKind.caption, it.startUs, it.endUs) },
        )
    }

internal fun captionCues(project: Project): List<SubtitleCue> = captionClips(project).map { clip ->
    SubtitleCue(clip.startUs, clip.endUs, clip.text?.content.orEmpty())
}

internal fun captionCommands(plan: CaptionPlan): List<Command> {
    val trackIds = plan.targets.map { it.trackId ?: UUID.randomUUID().toString() }
    val addTracks = plan.targets.indices
        .filter { plan.targets[it].trackId == null }
        .map { Command.AddTrack(TrackKind.video, plan.targets[it].name, trackIds[it]) }
    val removals = plan.removeClipIds.map { Command.RemoveClip(it, ripple = false) }
    val additions = plan.placements.map { placement ->
        val clip = newCaption(placement.startUs, placement.text, placement.endUs - placement.startUs)
        Command.AddClip(trackIds[placement.target], clip.copy(id = UUID.randomUUID().toString()))
    }
    return addTracks + removals + additions
}

internal fun splitCaptionCommand(clip: Clip, playheadUs: Long): Command.Split? =
    if (canSplitAt(clip, playheadUs)) Command.Split(clip.id, playheadUs) else null

internal fun splittableCaptionIds(clips: List<Clip>, playheadUs: Long): Set<String> =
    clips.filter { canSplitAt(it, playheadUs) }.mapTo(mutableSetOf()) { it.id }

private fun canSplitAt(clip: Clip, playheadUs: Long): Boolean = playheadUs > clip.startUs && playheadUs < clip.endUs
