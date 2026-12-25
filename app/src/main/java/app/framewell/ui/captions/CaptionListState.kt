package app.framewell.ui.captions

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import app.framewell.model.Clip

internal class CaptionListState {
    var editing by mutableStateOf<Clip?>(null)
    var searching by mutableStateOf(false)
    var query by mutableStateOf("")
    var selecting by mutableStateOf(false)
    var selected by mutableStateOf(emptySet<String>())
    var shiftTargets by mutableStateOf<Set<String>?>(null)

    fun openSearch() {
        searching = true
    }

    fun closeSearch() {
        searching = false
        query = ""
    }

    fun startSelecting() {
        selecting = true
    }

    fun stopSelecting() {
        selecting = false
        selected = emptySet()
    }

    fun toggle(clipId: String) {
        selected = if (clipId in selected) selected - clipId else selected + clipId
    }
}

@Composable
internal fun rememberCaptionListState(): CaptionListState = remember { CaptionListState() }
