package app.framewell.editor

import android.content.Context
import app.framewell.R
import app.framewell.engine.ClipPlacement
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.TrackKind
import java.util.UUID

internal const val STILL_DURATION_US = 5_000_000L

enum class PlaceMode { Insert, Overwrite }

data class SourceEdit(
    val media: Media,
    val sourceInUs: Long,
    val durationUs: Long,
    val atUs: Long,
    val mode: PlaceMode,
)

fun sourceEditCommands(context: Context, project: Project, selectedTrackId: String?, edit: SourceEdit): List<Command> {
    val kinds = edit.media.trackKinds()
    val linkId = if (kinds.size > 1) UUID.randomUUID().toString() else null
    val created = mutableListOf<Command>()
    val placements = kinds.map { kind ->
        val clip = edit.clipFor(kind, linkId)
        ClipPlacement(targetTrackId(context, project, selectedTrackId, kind, created), clip)
    }
    val placed = when (edit.mode) {
        PlaceMode.Insert -> Command.InsertClips(edit.atUs, placements)
        PlaceMode.Overwrite -> Command.OverwriteClips(edit.atUs, placements)
    }
    return created + placed
}

private fun SourceEdit.clipFor(kind: TrackKind, linkId: String?): Clip = Clip(
    mediaId = media.id,
    name = media.name,
    startUs = atUs,
    durationUs = durationUs,
    sourceInUs = sourceInUs,
    linkId = linkId,
    detachedAudio = linkId != null && kind == TrackKind.video,
)

private fun Media.trackKinds(): List<TrackKind> = when (kind) {
    MediaKind.audio -> listOf(TrackKind.audio)
    MediaKind.image -> listOf(TrackKind.video)
    MediaKind.video -> if (hasAudio) listOf(TrackKind.video, TrackKind.audio) else listOf(TrackKind.video)
}

private fun targetTrackId(
    context: Context,
    project: Project,
    selectedTrackId: String?,
    kind: TrackKind,
    created: MutableList<Command>,
): String {
    val existing = project.tracks.firstOrNull { it.id == selectedTrackId && it.kind == kind && !it.locked }
        ?: project.tracks.firstOrNull { it.kind == kind && !it.locked }
    if (existing != null) return existing.id
    val track = newTrack(context, project, kind)
    created += track
    return track.id
}

private fun newTrack(context: Context, project: Project, kind: TrackKind): Command.AddTrack {
    val label = if (kind == TrackKind.video) R.string.timeline_track_video else R.string.timeline_track_audio
    val number = project.tracks.count { it.kind == kind } + 1
    return Command.AddTrack(kind, context.getString(label, number), UUID.randomUUID().toString())
}
