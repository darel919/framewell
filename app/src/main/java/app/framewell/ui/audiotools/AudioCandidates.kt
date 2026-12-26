package app.framewell.ui.audiotools

import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track

internal data class AudioCandidate(val media: Media, val clip: Clip, val track: Track)

internal fun audioCandidates(project: Project): List<AudioCandidate> = project.tracks.flatMap { track ->
    track.clips.mapNotNull { clip ->
        val media = project.mediaById(clip.mediaId)?.takeIf { it.hasAudio } ?: return@mapNotNull null
        AudioCandidate(media, clip, track)
    }
}

internal fun hasAudio(project: Project, clip: Clip): Boolean = project.mediaById(clip.mediaId)?.hasAudio == true
