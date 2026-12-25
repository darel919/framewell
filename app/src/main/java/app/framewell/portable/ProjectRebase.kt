package app.framewell.portable

import app.framewell.engine.Command
import app.framewell.engine.ProjectCommand
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track

internal class RebasePlan(val media: List<ProjectCommand>, val timelines: Map<String, List<Command>>) {
    val isEmpty: Boolean get() = media.isEmpty() && timelines.isEmpty()
}

internal fun rebasePlan(
    project: Project,
    mediaRefs: Map<String, String>,
    lutRefs: Map<String, String>,
): RebasePlan = RebasePlan(
    media = mediaCommands(project, mediaRefs),
    timelines = project.sequences
        .associate { sequence -> sequence.id to sequence.tracks.flatMap { lutTrackCommands(it, lutRefs) } }
        .filterValues { it.isNotEmpty() },
)

private fun mediaCommands(project: Project, refs: Map<String, String>): List<ProjectCommand> = project.media.mapNotNull { media ->
    val rebased: Media = media.copy(uri = refs.resolve(media.uri), proxyPath = null)
    if (rebased == media) null else ProjectCommand.UpdateMedia(rebased)
}

private fun lutTrackCommands(track: Track, refs: Map<String, String>): List<Command> {
    val clips = track.clips.mapNotNull { clip -> clip.lutPath?.let { clip.copy(lutPath = refs.resolve(it)) } }
    if (clips.isEmpty()) return emptyList()
    val updates = clips.map { Command.UpdateClip(it) }
    if (!track.locked) return updates
    return listOf<Command>(Command.UpdateTrack(track.copy(locked = false))) +
        updates +
        Command.UpdateTrack(track)
}

private fun Map<String, String>.resolve(source: String): String =
    this[source] ?: throw ArchiveException(ArchiveFailure.missingEntry)
