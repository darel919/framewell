package app.framewell.ui.inspector

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.ConformMode
import app.framewell.model.Rate
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.sequences.FrameRate

@Composable
fun ConformControls(clip: Clip, editor: EditorViewModel) {
    val state by editor.state.collectAsStateWithLifecycle()
    val sequence = state.view.rate
    val source = state.view.mediaById(clip.mediaId)?.frameRate
    if (source == null) {
        Text(stringResource(R.string.conform_source_unknown), style = MaterialTheme.typography.bodySmall)
        return
    }
    if (!source.sameAs(sequence)) {
        RateMismatchWarning(source, sequence)
    }
    SwitchRow(
        label = stringResource(R.string.conform_interpret),
        checked = clip.conformMode == ConformMode.interpretAtSequenceRate,
    ) { interpret ->
        val mode = if (interpret) ConformMode.interpretAtSequenceRate else ConformMode.realTime
        editor.apply(Command.SetClipConform(clip.id, mode))
    }
}

@Composable
private fun RateMismatchWarning(source: Rate, sequence: Rate) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Icon(
            imageVector = Icons.Filled.Warning,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.error,
        )
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text(
                text = stringResource(R.string.conform_rates_differ, rateLabel(source), rateLabel(sequence)),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.error,
            )
            Text(stringResource(R.string.conform_real_time_note), style = MaterialTheme.typography.bodySmall)
        }
    }
}

@Composable
private fun rateLabel(rate: Rate): String {
    val known = FrameRate.of(rate)
    return if (known != null) {
        stringResource(known.label)
    } else {
        stringResource(R.string.conform_rate_fraction, rate.num, rate.den)
    }
}
