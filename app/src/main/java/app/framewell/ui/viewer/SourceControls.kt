package app.framewell.ui.viewer

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.FirstPage
import androidx.compose.material.icons.filled.Layers
import androidx.compose.material.icons.filled.LastPage
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.PlaylistAdd
import androidx.compose.material.icons.filled.PlaylistPlay
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material.icons.filled.VerticalSplit
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R

private val HEADER_RANGE_MIN_WIDTH = 520.dp

@Composable
internal fun SourceHeader(name: String, marks: SourceMarks, durationUs: Long, frameRate: Float) {
    val range = stringResource(
        R.string.viewer_marks_range,
        formatTimecode(marks.inOr(), frameRate),
        formatTimecode(marks.outOr(durationUs), frameRate),
    )
    val length = formatTimecode(marks.lengthUs(durationUs).coerceAtLeast(0L), frameRate)
    BoxWithConstraints(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp)) {
        SourceHeaderRow(name, range.takeIf { maxWidth >= HEADER_RANGE_MIN_WIDTH }, length)
    }
}

@Composable
private fun SourceHeaderRow(name: String, range: String?, length: String) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = name,
            style = MaterialTheme.typography.titleSmall,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        range?.let { TimeText(it) }
        TimeText(stringResource(R.string.source_duration, length))
    }
}

@Composable
internal fun SourceControls(
    playback: SourcePlayback,
    marks: SourceMarks,
    frameRate: Float,
    edits: SourceMonitorEdits,
) {
    FlowRow(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        SourceTransport(playback, edits)
        SourceMarkButtons(marks, edits)
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            TimeText(formatTimecode(playback.positionUs, frameRate))
            PlaceAtPlayheadButtons(edits)
            InsertButton(edits::insert)
        }
    }
}

@Composable
private fun SourceTransport(playback: SourcePlayback, edits: SourceMonitorEdits) {
    Row {
        TipIconButton(
            icon = Icons.Filled.SkipPrevious,
            label = stringResource(R.string.source_previous_frame),
            onClick = { edits.stepFrame(-1) },
        )
        TipIconButton(
            icon = if (playback.playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
            label = stringResource(if (playback.playing) R.string.viewer_pause else R.string.viewer_play),
            onClick = edits::togglePlay,
        )
        TipIconButton(
            icon = Icons.Filled.SkipNext,
            label = stringResource(R.string.source_next_frame),
            onClick = { edits.stepFrame(1) },
        )
        TipIconButton(
            icon = Icons.Filled.PlaylistPlay,
            label = stringResource(R.string.source_play_range),
            onClick = edits::playRange,
        )
    }
}

@Composable
private fun SourceMarkButtons(marks: SourceMarks, edits: SourceMonitorEdits) {
    Row {
        TipIconButton(
            icon = Icons.Filled.FirstPage,
            label = stringResource(R.string.viewer_mark_in),
            onClick = edits::markIn,
            selected = marks.inUs != null,
        )
        TipIconButton(
            icon = Icons.Filled.LastPage,
            label = stringResource(R.string.viewer_mark_out),
            onClick = edits::markOut,
            selected = marks.outUs != null,
        )
        TipIconButton(Icons.Filled.Clear, stringResource(R.string.viewer_clear_marks), edits::clear)
    }
}

@Composable
private fun PlaceAtPlayheadButtons(edits: SourceMonitorEdits) {
    Row {
        TipIconButton(
            icon = Icons.Filled.VerticalSplit,
            label = stringResource(R.string.source_insert_at_playhead),
            onClick = edits::insertAtPlayhead,
        )
        TipIconButton(
            icon = Icons.Filled.Layers,
            label = stringResource(R.string.source_overwrite_at_playhead),
            onClick = edits::overwriteAtPlayhead,
        )
    }
}

@Composable
private fun InsertButton(onClick: () -> Unit) {
    FilledTonalButton(onClick = onClick) {
        Icon(
            imageVector = Icons.Filled.PlaylistAdd,
            contentDescription = null,
            modifier = Modifier.size(ButtonDefaults.IconSize),
        )
        Spacer(Modifier.width(ButtonDefaults.IconSpacing))
        Text(stringResource(R.string.source_insert_timeline), maxLines = 1, softWrap = false)
    }
}

@Composable
private fun TimeText(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelLarge,
        maxLines = 1,
        softWrap = false,
        overflow = TextOverflow.Ellipsis,
    )
}
