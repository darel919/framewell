package app.framewell.ui.grade

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import app.framewell.R

private const val NUDGE_STEP = 0.05f

@Composable
internal fun Modifier.discSemantics(label: String, x: Float, y: Float, onMove: (Float, Float) -> Unit): Modifier {
    val description = stringResource(R.string.a11y_color_wheel, label)
    val nudges = listOf(
        CustomAccessibilityAction(stringResource(R.string.a11y_nudge_left)) { nudge(x, y, -NUDGE_STEP, 0f, onMove) },
        CustomAccessibilityAction(stringResource(R.string.a11y_nudge_right)) { nudge(x, y, NUDGE_STEP, 0f, onMove) },
        CustomAccessibilityAction(stringResource(R.string.a11y_nudge_up)) { nudge(x, y, 0f, NUDGE_STEP, onMove) },
        CustomAccessibilityAction(stringResource(R.string.a11y_nudge_down)) { nudge(x, y, 0f, -NUDGE_STEP, onMove) },
    )
    return semantics {
        contentDescription = description
        customActions = nudges
    }
}

private fun nudge(x: Float, y: Float, dx: Float, dy: Float, onMove: (Float, Float) -> Unit): Boolean {
    val next = clampToDisc(Offset(x + dx, y + dy))
    if (next.x == x && next.y == y) return false
    onMove(next.x, next.y)
    return true
}
