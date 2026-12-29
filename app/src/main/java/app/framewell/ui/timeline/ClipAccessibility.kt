package app.framewell.ui.timeline

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import app.framewell.R
import app.framewell.model.Clip

@Composable
fun Modifier.clipSemantics(clip: Clip, editable: Boolean, actions: TimelineActions): Modifier {
    val select = stringResource(R.string.a11y_clip_select)
    val split = stringResource(R.string.timeline_split)
    val trimStart = stringResource(R.string.timeline_trim_start)
    val trimEnd = stringResource(R.string.timeline_trim_end)
    return semantics(mergeDescendants = true) {
        onClick(label = select) {
            actions.tapClip(clip)
            true
        }
        if (editable) {
            customActions = listOf(
                CustomAccessibilityAction(split) { selectAndRun(clip, actions, TimelineAction.Split) },
                CustomAccessibilityAction(trimStart) { selectAndRun(clip, actions, TimelineAction.TrimStart) },
                CustomAccessibilityAction(trimEnd) { selectAndRun(clip, actions, TimelineAction.TrimEnd) },
            )
        }
    }
}

private fun selectAndRun(clip: Clip, actions: TimelineActions, action: TimelineAction): Boolean {
    actions.tapClip(clip)
    actions.perform(action)
    return true
}
