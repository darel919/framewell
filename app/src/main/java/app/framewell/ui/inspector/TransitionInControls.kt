package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import app.framewell.R
import app.framewell.model.Clip

@Composable
fun TransitionInControls(clip: Clip, edit: ClipEdit) {
    TransitionEdgeControls(
        clip = clip,
        edit = edit,
        edge = INCOMING_EDGE,
        label = R.string.transition_label,
        choices = TransitionChoice.entries,
        dissolveNote = R.string.transition_dissolve_incoming_only,
    )
}
