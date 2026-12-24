package app.framewell.ui.inspector

import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.BlendMode
import app.framewell.model.Clip
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.time.secondsToUs
import app.framewell.ui.time.usToSeconds

private const val DEFAULT_TRANSITION_US = 500_000L
private const val MIN_TRANSITION_SECONDS = 0.1f

@Composable
fun CompositeSection(clip: Clip, edit: ClipEdit) {
    InspectorSection(R.string.inspector_composite) {
        Text(stringResource(R.string.blend_mode_label), style = MaterialTheme.typography.labelLarge)
        ChoiceChips(
            options = BlendMode.entries,
            selected = clip.blendMode,
            labelOf = { stringResource(it.labelRes()) },
            onSelect = { mode -> edit { it.copy(blendMode = mode) } },
        )
        TransitionControls(clip, edit)
    }
}

@Composable
private fun TransitionControls(clip: Clip, edit: ClipEdit) {
    val transition = clip.transitionIn
    Text(stringResource(R.string.transition_label), style = MaterialTheme.typography.labelLarge)
    ChoiceChips(
        options = TransitionChoice.entries,
        selected = TransitionChoice.of(transition),
        labelOf = { stringResource(it.labelRes) },
        onSelect = { choice -> edit { c -> c.copy(transitionIn = choice.build(c.transitionIn)) } },
    )
    if (transition != null) {
        val maxSeconds = usToSeconds(clip.durationUs).coerceAtLeast(MIN_TRANSITION_SECONDS)
        ValueSlider(stringResource(R.string.transition_seconds), usToSeconds(transition.durationUs), 0f..maxSeconds) { v ->
            edit { c -> c.copy(transitionIn = c.transitionIn?.copy(durationUs = secondsToUs(v))) }
        }
    }
}

private enum class TransitionChoice(@StringRes val labelRes: Int, val kind: TransitionKind?) {
    None(R.string.transition_none, null),
    FadeFromBlack(R.string.transition_fade_from_black, TransitionKind.fadeFromBlack),
    CrossDissolve(R.string.transition_cross_dissolve, TransitionKind.crossDissolve),
    Wipe(R.string.transition_wipe, TransitionKind.wipe);

    fun build(current: Transition?): Transition? =
        kind?.let { Transition(it, current?.durationUs ?: DEFAULT_TRANSITION_US) }

    companion object {
        fun of(transition: Transition?): TransitionChoice =
            entries.firstOrNull { it.kind == transition?.kind } ?: None
    }
}

@StringRes
private fun BlendMode.labelRes(): Int = when (this) {
    BlendMode.normal -> R.string.blend_normal
    BlendMode.add -> R.string.blend_add
    BlendMode.multiply -> R.string.blend_multiply
    BlendMode.screen -> R.string.blend_screen
    BlendMode.overlay -> R.string.blend_overlay
}
