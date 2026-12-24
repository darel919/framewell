package app.framewell.ui.titles

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

internal class NudgeDraft(value: Float, private val axis: NudgeAxis) {
    private var committed = value
    private var shown by mutableFloatStateOf(value)
    private var typed by mutableStateOf<String?>(null)

    val text: String get() = typed ?: axis.format(shown)

    fun edit(input: String) {
        typed = input
    }

    fun nudge(direction: Int) {
        applyTyped()
        shown = axis.nudged(shown, direction)
    }

    fun settle(): Float? {
        applyTyped()
        if (shown == committed) return null
        committed = shown
        return shown
    }

    private fun applyTyped() {
        val input = typed ?: return
        typed = null
        shown = axis.parse(input) ?: shown
    }
}
