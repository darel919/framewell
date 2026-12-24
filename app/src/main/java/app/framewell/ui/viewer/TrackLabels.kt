package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.TrackRole

@StringRes
fun trackRoleLabelRes(role: TrackRole): Int = when (role) {
    TrackRole.none -> R.string.track_role_none
    TrackRole.narration -> R.string.track_role_narration
    TrackRole.dialogue -> R.string.track_role_dialogue
    TrackRole.music -> R.string.track_role_music
    TrackRole.effects -> R.string.track_role_effects
}
