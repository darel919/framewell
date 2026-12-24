package app.framewell.ui.timeline

import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind

internal val Project.displayTracks: List<Track>
    get() {
        val (video, audio) = tracks.partition { it.kind == TrackKind.video }
        return video.asReversed() + audio
    }
