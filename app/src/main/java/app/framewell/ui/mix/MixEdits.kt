package app.framewell.ui.mix

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Track

internal fun EditorViewModel.editTrack(trackId: String, change: (Track) -> Track) {
    val track = state.value.view.tracks.firstOrNull { it.id == trackId } ?: return
    apply(Command.UpdateTrack(change(track)))
}
