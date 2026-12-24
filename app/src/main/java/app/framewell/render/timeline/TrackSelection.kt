package app.framewell.render.timeline

import app.framewell.model.ClipKind
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind

internal object TrackSelection {
    fun visibleVideo(project: Project): List<Track> =
        project.tracks.filter { it.kind == TrackKind.video && !it.mute && it.clips.isNotEmpty() }

    fun pictureTracks(project: Project): List<Track> {
        val visible = visibleVideo(project)
        val topPicture = visible.indexOfLast { track -> track.clips.any { carriesPicture(it) } }
        return visible.take(topPicture + 1)
    }

    private fun carriesPicture(clip: Clip): Boolean = clip.kind == ClipKind.media || clip.kind == ClipKind.generator

    fun textTracks(project: Project): List<Track> = visibleVideo(project).drop(pictureTracks(project).size)

    fun audibleAudio(project: Project): List<Track> =
        project.tracks.filter { it.kind == TrackKind.audio && !isInactive(project, it) && hasSound(project, it) }

    fun soundingVideo(project: Project): List<Track> = visibleVideo(project).filter { hasSound(project, it) }

    fun hasSound(project: Project, track: Track): Boolean =
        track.clips.any { playsSound(it, project.mediaById(it.mediaId)) }

    fun isInactive(project: Project, track: Track): Boolean = when (track.kind) {
        TrackKind.video -> track.mute
        TrackKind.audio -> track.mute || isSilenced(project, track)
    }

    fun isSilenced(project: Project, track: Track): Boolean =
        audioSoloActive(project) && !(track.kind == TrackKind.audio && track.solo)

    fun playsSound(clip: Clip, media: Media?): Boolean = !clip.detachedAudio && carriesSound(media)

    private fun audioSoloActive(project: Project): Boolean = project.tracks.any { it.kind == TrackKind.audio && it.solo }

    private fun carriesSound(media: Media?): Boolean = media != null && (media.kind == MediaKind.audio || media.hasAudio)
}
