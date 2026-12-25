package app.framewell.ui.timeline.keyframes.detail

import androidx.annotation.StringRes
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Keyframe
import app.framewell.ui.timeline.keyframes.EaseHandles
import app.framewell.ui.timeline.keyframes.KEYFRAME_TOUCH
import app.framewell.ui.timeline.keyframes.holds

internal enum class EasePreset(@StringRes val label: Int, val handles: EaseHandles?) {
    Linear(R.string.keyframe_ease_linear, EaseHandles.Linear),
    EaseIn(R.string.keyframes_ease_in, EaseHandles.EaseIn),
    EaseOut(R.string.keyframes_ease_out, EaseHandles.EaseOut),
    EaseInOut(R.string.keyframes_ease_in_out, EaseHandles.EaseInOut),
    Hold(R.string.keyframes_ease_hold, null),
    ;

    companion object {
        fun of(segment: Keyframe, handles: EaseHandles): EasePreset? =
            if (segment.holds()) Hold else entries.firstOrNull { it.handles == handles }
    }
}

@Composable
internal fun EasePresetRow(active: EasePreset?, onSelect: (EasePreset) -> Unit) {
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        EasePreset.entries.forEach { preset ->
            FilterChip(
                selected = preset == active,
                onClick = { if (preset != active) onSelect(preset) },
                label = { Text(stringResource(preset.label)) },
                modifier = Modifier.heightIn(min = KEYFRAME_TOUCH),
            )
        }
    }
}
