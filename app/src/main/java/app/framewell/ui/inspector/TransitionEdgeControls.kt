package app.framewell.ui.inspector

import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.time.secondsToUs
import app.framewell.ui.time.usToSeconds

private const val MIN_TRANSITION_SECONDS = 0.1f

internal class TransitionEdge(
    val read: (Clip) -> Transition?,
    val write: (Clip, Transition?) -> Clip,
)

internal val INCOMING_EDGE = TransitionEdge(
    read = { it.transitionIn },
    write = { clip, transition -> clip.copy(transitionIn = transition) },
)

internal val OUTGOING_EDGE = TransitionEdge(
    read = { it.transitionOut },
    write = { clip, transition -> clip.copy(transitionOut = transition) },
)

@Composable
internal fun TransitionEdgeControls(
    clip: Clip,
    edit: ClipEdit,
    edge: TransitionEdge,
    @StringRes label: Int,
    choices: List<TransitionChoice>,
    @StringRes dissolveNote: Int,
) {
    val transition = edge.read(clip)
    Text(stringResource(label), style = MaterialTheme.typography.labelLarge)
    ChoiceChips(
        options = choices,
        selected = TransitionChoice.of(transition),
        labelOf = { stringResource(it.labelRes) },
        onSelect = { choice -> edit { c -> edge.write(c, choice.build(edge.read(c), c.durationUs)) } },
    )
    if (transition?.kind == TransitionKind.crossDissolve) {
        Text(stringResource(dissolveNote), style = MaterialTheme.typography.bodySmall)
    }
    if (transition != null) {
        val maxSeconds = usToSeconds(clip.durationUs).coerceAtLeast(MIN_TRANSITION_SECONDS)
        ValueSlider(
            label = stringResource(R.string.transition_seconds),
            value = usToSeconds(transition.durationUs),
            range = MIN_TRANSITION_SECONDS..maxSeconds,
        ) { v ->
            edit { c -> edge.write(c, edge.read(c)?.withDuration(secondsToUs(v), c.durationUs)) }
        }
    }
}

private fun Transition.withDuration(durationUs: Long, clipDurationUs: Long): Transition {
    val clamped = TransitionChoice.of(this).build(copy(durationUs = durationUs), clipDurationUs)
    return clamped?.let { copy(durationUs = it.durationUs) } ?: this
}
