package app.framewell.ui.viewer

import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.FirstPage
import androidx.compose.material.icons.filled.LastPage
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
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
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.model.Media

private data class SourceMarks(val inUs: Long? = null, val outUs: Long? = null)

@Composable
fun SourceViewer(editor: EditorViewModel, mediaId: String?, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val media = state.view.mediaById(mediaId)
    val playback = rememberSourcePlayback(playbackUri(media))
    var marks by remember(mediaId) { mutableStateOf(SourceMarks()) }
    val invalidRange = stringResource(R.string.viewer_invalid_range)
    Column(
        modifier = modifier
            .fillMaxSize()
            .focusable()
            .onKeyEvent { event ->
                handleSourceKey(event, playback::togglePlayback, { marks = marks.copy(inUs = playback.positionUs) }, { marks = marks.copy(outUs = playback.positionUs) })
            },
    ) {
        if (media == null) {
            Text(stringResource(R.string.viewer_no_source), modifier = Modifier.padding(16.dp))
            return@Column
        }
        SourceSurface(playback = playback, media = media, modifier = Modifier.weight(1f).fillMaxWidth())
        SourceScrubber(playback = playback)
        SourceControls(
            marks = marks,
            durationUs = media.durationUs,
            onMarkIn = { marks = marks.copy(inUs = playback.positionUs) },
            onMarkOut = { marks = marks.copy(outUs = playback.positionUs) },
            onClear = { marks = SourceMarks() },
            onInsert = { insertMarkedRange(editor, media, marks, invalidRange) },
        )
    }
}

@Composable
private fun SourceSurface(playback: SourcePlayback, media: Media, modifier: Modifier) {
    Box(modifier = modifier, contentAlignment = Alignment.Center) {
        PlayerSurface(player = playback.player, modifier = Modifier.fillMaxSize())
        if (media.offline) {
            Text(stringResource(R.string.viewer_source_offline), style = MaterialTheme.typography.titleMedium)
        }
    }
}

@Composable
private fun SourceScrubber(playback: SourcePlayback) {
    val max = playback.durationUs.coerceAtLeast(1L).toFloat()
    Row(modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        TipIconButton(
            icon = if (playback.playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
            label = stringResource(if (playback.playing) R.string.viewer_pause else R.string.viewer_play),
            onClick = playback::togglePlayback,
        )
        Text(
            text = formatClock(playback.positionUs),
            style = MaterialTheme.typography.labelLarge,
            maxLines = 1,
            softWrap = false,
            modifier = Modifier.padding(horizontal = 8.dp),
        )
        Slider(
            value = playback.positionUs.toFloat().coerceIn(0f, max),
            valueRange = 0f..max,
            onValueChange = { playback.seekTo(it.toLong()) },
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun SourceControls(
    marks: SourceMarks,
    durationUs: Long,
    onMarkIn: () -> Unit,
    onMarkOut: () -> Unit,
    onClear: () -> Unit,
    onInsert: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        TipIconButton(icon = Icons.Filled.FirstPage, label = stringResource(R.string.viewer_mark_in), onClick = onMarkIn, selected = marks.inUs != null)
        TipIconButton(icon = Icons.Filled.LastPage, label = stringResource(R.string.viewer_mark_out), onClick = onMarkOut, selected = marks.outUs != null)
        TipIconButton(icon = Icons.Filled.Clear, label = stringResource(R.string.viewer_clear_marks), onClick = onClear)
        Text(
            text = stringResource(R.string.viewer_marks_range, formatClock(marks.inUs ?: 0L), formatClock(marks.outUs ?: durationUs)),
            style = MaterialTheme.typography.labelMedium,
            maxLines = 1,
            softWrap = false,
            modifier = Modifier.weight(1f),
        )
        TextButton(onClick = onInsert) { Text(stringResource(R.string.viewer_insert)) }
    }
}

private fun handleSourceKey(
    event: KeyEvent,
    onToggle: () -> Unit,
    onMarkIn: () -> Unit,
    onMarkOut: () -> Unit,
): Boolean {
    if (event.type != KeyEventType.KeyDown) return false
    return when (event.key) {
        Key.Spacebar -> true.also { onToggle() }
        Key.I -> true.also { onMarkIn() }
        Key.O -> true.also { onMarkOut() }
        else -> false
    }
}

private fun insertMarkedRange(editor: EditorViewModel, media: Media, marks: SourceMarks, invalidRange: String) {
    val inUs = marks.inUs ?: 0L
    val length = marks.outUs?.minus(inUs)
    if (length != null && length <= 0L) {
        editor.post(UserMessage.Toast(invalidRange))
        return
    }
    editor.insertIntoTimeline(media.id, sourceInUs = inUs, durationUs = length)
}
