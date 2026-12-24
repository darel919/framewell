package app.framewell.ui.viewer

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.FullscreenExit
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import app.framewell.R

@Composable
fun BoxScope.TheatreControls(
    timecode: String,
    playing: Boolean,
    playheadUs: Long,
    durationUs: Long,
    scrubSource: MutableInteractionSource,
    onToggle: () -> Unit,
    onSeek: (Long) -> Unit,
    onExit: () -> Unit,
) {
    TheatreExitButton(onExit, Modifier.align(Alignment.TopEnd))
    TheatreTransportBar(
        timecode = timecode,
        playing = playing,
        playheadUs = playheadUs,
        durationUs = durationUs,
        scrubSource = scrubSource,
        onToggle = onToggle,
        onSeek = onSeek,
        modifier = Modifier.align(Alignment.BottomCenter),
    )
}

@Composable
private fun TheatreExitButton(onExit: () -> Unit, modifier: Modifier) {
    Box(modifier.windowInsetsPadding(WindowInsets.safeDrawing)) {
        TipIconButton(
            icon = Icons.Filled.FullscreenExit,
            label = stringResource(R.string.monitor_theatre_exit),
            onClick = onExit,
        )
    }
}

@Composable
private fun TheatreTransportBar(
    timecode: String,
    playing: Boolean,
    playheadUs: Long,
    durationUs: Long,
    scrubSource: MutableInteractionSource,
    onToggle: () -> Unit,
    onSeek: (Long) -> Unit,
    modifier: Modifier,
) {
    val max = durationUs.coerceAtLeast(1L).toFloat()
    val scrubLabel = stringResource(R.string.monitor_scrub)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom))
            .background(MaterialTheme.colorScheme.surfaceContainerLow.copy(alpha = 0.8f))
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TipIconButton(
            icon = if (playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
            label = stringResource(if (playing) R.string.viewer_pause else R.string.viewer_play),
            onClick = onToggle,
        )
        Text(
            text = timecode,
            style = MaterialTheme.typography.titleSmall,
            fontFamily = FontFamily.Monospace,
            maxLines = 1,
            softWrap = false,
            modifier = Modifier.padding(horizontal = 8.dp),
        )
        Slider(
            value = playheadUs.toFloat().coerceIn(0f, max),
            onValueChange = { onSeek(it.toLong()) },
            valueRange = 0f..max,
            interactionSource = scrubSource,
            modifier = Modifier.weight(1f).semantics { contentDescription = scrubLabel },
        )
    }
}
