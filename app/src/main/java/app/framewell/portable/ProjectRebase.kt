package app.framewell.portable

import app.framewell.engine.Command
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track

internal fun rebaseCommands(
    project: Project,
    mediaRefs: Map<String, String>,
    lutRefs: Map<String, String>,
): List<Command> = mediaCommands(project, mediaRefs) + lutCommands(project, lutRefs)

private fun mediaCommands(project: Project, refs: Map<String, String>): List<Command> = project.media.mapNotNull { media ->
    val rebased: Media = media.copy(uri = refs.resolve(media.uri), proxyPath = null)
    if (rebased == media) null else Command.UpdateMedia(rebased)
}

private fun lutCommands(project: Project, refs: Map<String, String>): List<Command> {
    val active = project.sequenceId
    val visits = (listOf(active to project.tracks) + project.sequences.map { it.id to it.tracks })
        .map { (sequenceId, tracks) -> sequenceId to tracks.flatMap { lutTrackCommands(it, refs) } }
        .filter { (_, commands) -> commands.isNotEmpty() }
    if (visits.isEmpty()) return emptyList()
    val switched = visits.flatMap { (sequenceId, commands) ->
        listOf<Command>(Command.SwitchSequence(sequenceId)) + commands
    }
    return switched + Command.SwitchSequence(active)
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
