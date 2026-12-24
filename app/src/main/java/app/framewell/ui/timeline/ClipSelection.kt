package app.framewell.ui.timeline

import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track

fun expandLinked(project: Project, clipIds: Set<String>, linked: Boolean): Set<String> {
    if (!linked) return clipIds
    val links = clipIds.mapNotNullTo(HashSet()) { project.clipById(it)?.linkId }
    if (links.isEmpty()) return clipIds
    val peers = project.tracks.asSequence()
        .flatMap { it.clips.asSequence() }
        .filter { clip -> clip.linkId?.let { it in links } == true }
        .map { it.id }
    return clipIds + peers
}

fun expandEditable(project: Project, clipIds: Set<String>, linked: Boolean): Set<String> =
    unlockedClips(project, expandLinked(project, clipIds, linked)).mapTo(HashSet()) { it.id }

fun forwardOnTrack(track: Track, clip: Clip): Set<String> =
    track.clips.filter { it.startUs >= clip.startUs }.mapTo(HashSet()) { it.id }

fun unlockedClips(project: Project, clipIds: Set<String>): List<Clip> = editableClips(project).filter { it.id in clipIds }

fun unlockedLinkedClips(project: Project, linkIds: Set<String>): List<Clip> =
    editableClips(project).filter { clip -> clip.linkId?.let { it in linkIds } == true }

private fun editableClips(project: Project): List<Clip> = project.tracks.filter { !it.locked }.flatMap { it.clips }
