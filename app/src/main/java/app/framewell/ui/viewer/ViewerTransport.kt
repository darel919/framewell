package app.framewell.ui.viewer

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Hd
import androidx.compose.material.icons.filled.Hearing
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Speed
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.VolumeUp
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.ui.controls.OverflowMenu
import app.framewell.ui.controls.ToolbarItem

private val FullTransportWidth = 720.dp

@Composable
fun ViewerTransport(preview: PreviewViewModel, timecode: String, modifier: Modifier = Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val settings by preview.settings.collectAsStateWithLifecycle()
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val full = maxWidth >= FullTransportWidth
        Row(Modifier.padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            TipIconButton(
                icon = if (playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
                label = stringResource(if (playing) R.string.viewer_pause else R.string.viewer_play),
                onClick = preview::togglePlayback,
            )
            Text(
                text = timecode,
                style = MaterialTheme.typography.titleSmall,
                fontFamily = FontFamily.Monospace,
                maxLines = 1,
                softWrap = false,
                modifier = Modifier.padding(horizontal = 8.dp),
            )
            Spacer(Modifier.weight(1f))
            if (full) FullControls(preview, settings) else OverflowMenu(compactItems(preview, settings))
        }
    }
}

@Composable
private fun FullControls(preview: PreviewViewModel, settings: PreviewSettings) {
    VolumeControl(volume = settings.volume, onChange = preview::setVolume)
    TipIconButton(
        icon = Icons.Filled.Hearing,
        label = stringResource(R.string.viewer_dim),
        onClick = preview::toggleDim,
        selected = settings.dimmed,
    )
    TipIconButton(
        icon = if (settings.effectsDisabled) Icons.Filled.VisibilityOff else Icons.Filled.Visibility,
        label = stringResource(R.string.viewer_disable_effects),
        onClick = { preview.setEffectsDisabled(!settings.effectsDisabled) },
        selected = settings.effectsDisabled,
    )
    ScaleMenu(scale = settings.scale, onSelect = preview::setScale)
    RateMenu(rate = settings.rate, onSelect = preview::setRate)
}

@Composable
private fun compactItems(preview: PreviewViewModel, settings: PreviewSettings): List<ToolbarItem> {
    val controls = listOf(
        ToolbarItem(
            Icons.Filled.VolumeUp,
            stringResource(R.string.viewer_mute),
            { preview.setVolume(if (settings.volume > 0f) 0f else 1f) },
            selected = settings.volume == 0f,
        ),
        ToolbarItem(Icons.Filled.Hearing, stringResource(R.string.viewer_dim), preview::toggleDim, selected = settings.dimmed),
        ToolbarItem(
            Icons.Filled.Visibility,
            stringResource(R.string.viewer_disable_effects),
            { preview.setEffectsDisabled(!settings.effectsDisabled) },
            selected = settings.effectsDisabled,
        ),
    )
    val scales = PreviewScale.entries.map { option ->
        ToolbarItem(
            Icons.Filled.Hd,
            stringResource(R.string.viewer_resolution, stringResource(option.labelRes)),
            { preview.setScale(option) },
            selected = option == settings.scale,
        )
    }
    val rates = PreviewRate.entries.map { option ->
        ToolbarItem(
            Icons.Filled.Speed,
            stringResource(R.string.viewer_frame_rate, stringResource(option.labelRes)),
            { preview.setRate(option) },
            selected = option == settings.rate,
        )
    }
    return controls + scales + rates
}

@Composable
private fun VolumeControl(volume: Float, onChange: (Float) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        TipIconButton(
            icon = Icons.Filled.VolumeUp,
            label = stringResource(R.string.viewer_volume),
            onClick = { onChange(if (volume > 0f) 0f else 1f) },
        )
        Slider(
            value = volume,
            onValueChange = onChange,
            valueRange = 0f..1f,
            modifier = Modifier.width(120.dp),
        )
    }
}

@Composable
private fun ScaleMenu(scale: PreviewScale, onSelect: (PreviewScale) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(R.string.viewer_resolution, stringResource(scale.labelRes)))
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            PreviewScale.entries.forEach { option ->
                DropdownMenuItem(
                    text = { Text(stringResource(option.labelRes)) },
                    onClick = {
                        onSelect(option)
                        expanded = false
                    },
                )
            }
        }
    }
}

@Composable
private fun RateMenu(rate: PreviewRate, onSelect: (PreviewRate) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(R.string.viewer_frame_rate, stringResource(rate.labelRes)))
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            PreviewRate.entries.forEach { option ->
                DropdownMenuItem(
                    text = { Text(stringResource(option.labelRes)) },
                    onClick = {
                        onSelect(option)
                        expanded = false
                    },
                )
            }
        }
    }
}
