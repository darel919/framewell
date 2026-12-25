package app.framewell.ui.captions

import app.framewell.editor.EditorViewModel
import app.framewell.editor.insertOverlay
import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.snapToFrameUs

internal class CaptionEdits(private val editor: EditorViewModel, private val preview: PreviewViewModel) {
    fun addAtPlayhead(text: String) {
        val view = editor.state.value.view
        editor.insertOverlay(newCaption(playheadUs(view), text))
    }

    fun update(clip: Clip) {
        editor.apply(Command.UpdateClip(clip))
    }

    fun splitAtPlayhead(clipId: String) {
        val view = editor.state.value.view
        val command = view.clipById(clipId)?.let { splitCaptionCommand(it, playheadUs(view)) } ?: return
        editor.applyTo(view.sequenceId, command)
    }

    fun shift(moves: List<ClipMove>) {
        val sequenceId = editor.state.value.view.sequenceId
        editor.applyTo(sequenceId, Command.MoveClips(moves))
    }

    fun delete(clipId: String) {
        editor.apply(Command.RemoveClip(clipId, ripple = false))
    }

    private fun playheadUs(view: Project): Long = snapToFrameUs(preview.positionUs.value, view.frameRate)
}
