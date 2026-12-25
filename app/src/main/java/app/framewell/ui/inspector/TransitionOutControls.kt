package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import app.framewell.R
import app.framewell.model.Clip

private val OUTGOING_CHOICES = listOf(TransitionChoice.None, TransitionChoice.CrossDissolve, TransitionChoice.Wipe)

@Composable
fun TransitionOutControls(clip: Clip, edit: ClipEdit) {
    TransitionEdgeControls(
        clip = clip,
        edit = edit,
        edge = OUTGOING_EDGE,
        label = R.string.transition_out_label,
        choices = OUTGOING_CHOICES,
        dissolveNote = R.string.transition_dissolve_outgoing_only,
    )
}
