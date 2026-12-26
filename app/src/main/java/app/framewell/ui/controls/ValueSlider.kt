package app.framewell.ui.controls

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import app.framewell.R
import app.framewell.model.EffectParameter

@Composable
fun ValueSlider(
    label: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    decimals: Int = 2,
    modifier: Modifier = Modifier,
    onCommit: (Float) -> Unit,
) {
    var pending by remember(value) { mutableStateOf<Float?>(null) }
    val shown = pending ?: value
    val readout = stringResource(R.string.slider_readout, label, "%.${decimals}f".format(shown))
    Column(modifier) {
        Text(readout, style = MaterialTheme.typography.bodyMedium)
        Slider(
            value = shown,
            onValueChange = { pending = it },
            onValueChangeFinished = { pending?.takeIf { it != value }?.let(onCommit) },
            valueRange = range,
            modifier = Modifier.semantics { contentDescription = readout },
        )
    }
}

@Composable
internal fun ValueSlider(
    parameter: EffectParameter,
    value: Float,
    modifier: Modifier = Modifier,
    onCommit: (Float) -> Unit,
) {
    ValueSlider(
        label = stringResource(parameter.labelRes),
        value = value,
        range = parameter.range,
        decimals = parameter.decimals,
        modifier = modifier,
        onCommit = onCommit,
    )
}
