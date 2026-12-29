package app.framewell.editor

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.MediaKind
import app.framewell.model.TrackKind

@StringRes
internal fun TrackKind.freeTrackHint(): Int = when (this) {
    TrackKind.video -> R.string.editor_no_free_track_video
    TrackKind.audio -> R.string.editor_no_free_track_audio
}

@StringRes
internal fun MediaKind.replacementHint(): Int = when (this) {
    MediaKind.video -> R.string.editor_relink_wrong_type_video
    MediaKind.audio -> R.string.editor_relink_wrong_type_audio
    MediaKind.image -> R.string.editor_relink_wrong_type_image
}
