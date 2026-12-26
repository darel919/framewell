package app.framewell.ui.inspector

import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip

typealias ClipEdit = ((Clip) -> Clip) -> Unit

fun EditorViewModel.editClip(clipId: String, change: (Clip) -> Clip) {
    editClipIn(state.value.view.sequenceId, clipId, change)
}
