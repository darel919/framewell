package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import app.framewell.R
import app.framewell.model.Clip

@Composable
fun CompositeSection(clip: Clip, edit: ClipEdit) {
    InspectorSection(R.string.inspector_composite) {
        TransitionInControls(clip, edit)
        TransitionOutControls(clip, edit)
    }
}
