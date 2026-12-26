package app.framewell.ui.effects

import androidx.annotation.StringRes
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.inspector.ClipEdit
import app.framewell.ui.inspector.InspectorSection
import app.framewell.ui.inspector.TransitionInControls
import app.framewell.ui.inspector.TransitionOutControls
import app.framewell.ui.inspector.editClip
import app.framewell.ui.time.secondsToUs
import app.framewell.ui.time.usToSeconds
import app.framewell.ui.time.usToSecondsText

private val FADE_PRESETS_US = listOf(0L, 500_000L, 1_000_000L, 2_000_000L)
private const val MIN_SLIDER_SECONDS = 0.1f
private val FADE_CHIP_MIN_HEIGHT = 48.dp

@Composable
fun TransitionsSection(clip: Clip, editor: EditorViewModel) {
    val edit: ClipEdit = { change -> editor.editClip(clip.id, change) }
    InspectorSection(R.string.transitions_title) {
        TransitionInControls(clip, edit)
        TransitionOutControls(clip, edit)
        FadeControl(
            label = R.string.transitions_fade_in,
            fadeUs = clip.fadeInUs,
            budgetUs = clip.fadeInBudgetUs(),
            onCommit = { us -> editor.editClip(clip.id) { it.withFadeIn(us) } },
        )
        FadeControl(
            label = R.string.transitions_fade_out,
            fadeUs = clip.fadeOutUs,
            budgetUs = clip.fadeOutBudgetUs(),
            onCommit = { us -> editor.editClip(clip.id) { it.withFadeOut(us) } },
        )
    }
}

@Composable
private fun FadeControl(@StringRes label: Int, fadeUs: Long, budgetUs: Long, onCommit: (Long) -> Unit) {
    val shownUs = fadeUs.coerceIn(0L, budgetUs)
    Text(stringResource(label), style = MaterialTheme.typography.labelLarge)
    FadePresetRow(selectedUs = shownUs, budgetUs = budgetUs, onSelect = onCommit)
    ValueSlider(
        label = stringResource(R.string.transition_seconds),
        value = usToSeconds(shownUs),
        range = 0f..usToSeconds(budgetUs).coerceAtLeast(MIN_SLIDER_SECONDS),
        onCommit = { seconds -> onCommit(secondsToUs(seconds)) },
    )
}

@Composable
private fun FadePresetRow(selectedUs: Long, budgetUs: Long, onSelect: (Long) -> Unit) {
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        FADE_PRESETS_US.forEach { preset ->
            FilterChip(
                selected = preset == selectedUs,
                onClick = { if (preset != selectedUs) onSelect(preset) },
                enabled = preset <= budgetUs,
                label = { Text(presetLabel(preset)) },
                modifier = Modifier.heightIn(min = FADE_CHIP_MIN_HEIGHT),
            )
        }
    }
}

@Composable
private fun presetLabel(us: Long): String = if (us == 0L) {
    stringResource(R.string.transitions_fade_off)
} else {
    stringResource(R.string.transitions_fade_seconds, usToSecondsText(us))
}

private fun Clip.fadeInBudgetUs(): Long = (durationUs - fadeOutUs).coerceAtLeast(0L)

private fun Clip.fadeOutBudgetUs(): Long = (durationUs - fadeInUs).coerceAtLeast(0L)

private fun Clip.withFadeIn(us: Long): Clip = copy(fadeInUs = us.coerceIn(0L, fadeInBudgetUs()))

private fun Clip.withFadeOut(us: Long): Clip = copy(fadeOutUs = us.coerceIn(0L, fadeOutBudgetUs()))
