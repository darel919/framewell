package app.framewell.editor

import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind

internal fun overlayTrack(project: Project, clip: Clip, selectedTrackId: String?): Track? {
    val videos = project.tracks.filter { it.kind == TrackKind.video }
    val highestOccupied = videos.indexOfLast { track -> track.clips.any { it.overlaps(clip) } }
    val free = videos.drop(highestOccupied + 1).filter { !it.locked }
    return free.firstOrNull { it.id == selectedTrackId }
        ?: free.firstOrNull { track -> track.clips.any { it.kind == clip.kind } }
        ?: free.firstOrNull()
}

private fun Clip.overlaps(other: Clip): Boolean = startUs < other.endUs && endUs > other.startUs
