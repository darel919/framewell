package app.framewell.ui.timeline

import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.render.timeline.TrackSelection

internal const val INACTIVE_TRACK_ALPHA = 0.4f

fun Modifier.dimWhenInactive(project: Project, track: Track): Modifier =
    if (TrackSelection.isInactive(project, track)) alpha(INACTIVE_TRACK_ALPHA) else this
