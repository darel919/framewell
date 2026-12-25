package app.framewell.ui.viewer

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Fullscreen
import androidx.compose.material.icons.filled.Hd
import androidx.compose.material.icons.filled.Hearing
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.ui.controls.OverflowMenu
import app.framewell.ui.controls.ToolbarItem
import app.framewell.ui.viewer.guides.GuideMenu
import app.framewell.ui.viewer.guides.GuideSettings
import app.framewell.ui.viewer.guides.guideItems

private val FullTransportWidth = 720.dp

@Composable
fun ViewerTransport(preview: PreviewViewModel, timecode: String, onTheatre: () -> Unit, modifier: Modifier = Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val settings by preview.settings.collectAsStateWithLifecycle()
    val guides by preview.guides.collectAsStateWithLifecycle()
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
            if (full) {
                FullControls(preview, settings, guides, onTheatre)
            } else {
                OverflowMenu(compactItems(preview, settings, guides, onTheatre))
            }
        }
    }
}

@Composable
private fun FullControls(preview: PreviewViewModel, settings: PreviewSettings, guides: GuideSettings, onTheatre: () -> Unit) {
    VolumeControl(volume = settings.volume, onChange = preview::setVolume)
    TipIconButton(
        icon = Icons.Filled.Hearing,
        label = stringResource(R.string.viewer_dim),
        onClick = preview::toggleDim,
        selected = settings.dimmed,
    )
    TipIconButton(
        icon = Icons.Filled.Fullscreen,
        label = stringResource(R.string.monitor_theatre),
        onClick = onTheatre,
    )
    ScaleMenu(scale = settings.scale, onSelect = preview::setScale)
    GuideMenu(guideItems(guides, preview::setGuides))
}

@Composable
private fun compactItems(
    preview: PreviewViewModel,
    settings: PreviewSettings,
    guides: GuideSettings,
    onTheatre: () -> Unit,
): List<ToolbarItem> {
    val controls = listOf(
        ToolbarItem(
            Icons.Filled.VolumeUp,
            stringResource(R.string.viewer_mute),
            { preview.setVolume(if (settings.volume > 0f) 0f else 1f) },
            selected = settings.volume == 0f,
        ),
        ToolbarItem(Icons.Filled.Hearing, stringResource(R.string.viewer_dim), preview::toggleDim, selected = settings.dimmed),
        ToolbarItem(Icons.Filled.Fullscreen, stringResource(R.string.monitor_theatre), onTheatre),
    )
    val scales = PreviewScale.entries.map { option ->
        ToolbarItem(
            Icons.Filled.Hd,
            stringResource(R.string.monitor_playback_resolution, stringResource(option.labelRes)),
            { preview.setScale(option) },
            selected = option == settings.scale,
        )
    }
    return controls + scales + guideItems(guides, preview::setGuides)
}

@Composable
private fun VolumeControl(volume: Float, onChange: (Float) -> Unit) {
    val readout = stringResource(
        R.string.slider_readout,
        stringResource(R.string.viewer_volume),
        "%.0f%%".format(volume * 100f),
    )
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
            modifier = Modifier.width(120.dp).semantics { contentDescription = readout },
        )
    }
}

@Composable
private fun ScaleMenu(scale: PreviewScale, onSelect: (PreviewScale) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(R.string.monitor_playback_resolution, stringResource(scale.labelRes)))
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
