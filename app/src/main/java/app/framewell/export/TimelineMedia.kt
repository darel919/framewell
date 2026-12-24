package app.framewell.export

import app.framewell.model.ClipKind
import app.framewell.model.Project
import app.framewell.render.timeline.TrackSelection

internal fun neededMediaIds(project: Project): List<String> = project.tracks
    .flatMap { track -> track.clips }
    .filter { clip -> clip.kind == ClipKind.media }
    .mapNotNull { clip -> clip.mediaId }
    .distinct()

internal fun timelineHasAudio(project: Project): Boolean =
    TrackSelection.audibleAudio(project).isNotEmpty() || TrackSelection.soundingVideo(project).isNotEmpty()
