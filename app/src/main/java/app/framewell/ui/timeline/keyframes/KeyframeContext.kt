package app.framewell.ui.timeline.keyframes

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.render.visual.Animatable
import app.framewell.ui.viewer.PreviewViewModel

internal class KeyframeContext(
    val editor: EditorViewModel,
    private val preview: PreviewViewModel,
    val clip: Clip,
    private val playheadClipUs: Long,
    val frameUs: Long,
    val ui: KeyframeUiState,
) {
    val clipTimeUs: Long = playheadClipUs.coerceIn(0L, clip.durationUs)
    val playheadVisible: Boolean = playheadClipUs in 0L..clip.durationUs

    fun seek(timeUs: Long) {
        preview.seekTo(clip.startUs + timeUs.coerceIn(0L, clip.durationUs))
    }
}

internal data class KeySelection(val property: Animatable, val index: Int)

internal class KeyframeUiState {
    var expanded: Animatable? by mutableStateOf(null)
        private set
    var selection: KeySelection? by mutableStateOf(null)
        private set

    fun toggleExpanded(property: Animatable) {
        expanded = if (expanded == property) null else property
    }

    fun select(property: Animatable, index: Int) {
        selection = KeySelection(property, index)
        expanded = property
    }

    fun clearSelection() {
        selection = null
    }
}
