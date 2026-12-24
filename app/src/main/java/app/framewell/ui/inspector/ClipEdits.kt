package app.framewell.ui.inspector

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip

typealias ClipEdit = ((Clip) -> Clip) -> Unit

fun EditorViewModel.editClip(clipId: String, change: (Clip) -> Clip) {
    val clip = state.value.view.clipById(clipId) ?: return
    apply(Command.UpdateClip(change(clip)))
}
