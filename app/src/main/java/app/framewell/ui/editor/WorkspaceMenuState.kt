package app.framewell.ui.editor

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

enum class MenuPhase { Closed, Tapped, Held }

class WorkspaceMenuState {
    var phase by mutableStateOf(MenuPhase.Closed)
        private set
    var highlighted by mutableStateOf<Workspace?>(null)
        private set

    fun toggleTapped() {
        phase = if (phase == MenuPhase.Closed) MenuPhase.Tapped else MenuPhase.Closed
        highlighted = null
    }

    fun beginHold() {
        phase = MenuPhase.Held
        highlighted = null
    }

    fun highlight(workspace: Workspace?) {
        highlighted = workspace
    }

    fun endHold(): Workspace? {
        val picked = highlighted
        dismiss()
        return picked
    }

    fun dismiss() {
        phase = MenuPhase.Closed
        highlighted = null
    }
}
