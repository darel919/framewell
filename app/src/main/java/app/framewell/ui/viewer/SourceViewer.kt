package app.framewell.ui.viewer

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerId
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.SourceMatch
import app.framewell.model.Media
import app.framewell.ui.time.fractionOfDuration

private val RANGE_LANE_HEIGHT = 48.dp
private val RANGE_BAR_INSET = 14.dp
private val HANDLE_WIDTH = 6.dp
private val HANDLE_REACH = 24.dp
private val PLAYHEAD_WIDTH = 2.dp

class SourceMarksViewModel : ViewModel() {
    private val marks = mutableStateMapOf<String, SourceMarks>()

    fun marksFor(mediaId: String): SourceMarks = marks[mediaId] ?: SourceMarks()

    fun set(mediaId: String, value: SourceMarks) {
        marks[mediaId] = value
    }
}

@Composable
fun SourceViewer(
    editor: EditorViewModel,
    mediaId: String?,
    modifier: Modifier = Modifier,
    programPlaying: Boolean = false,
    onPlay: () -> Unit = {},
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val match = rememberSourceMatch(editor, mediaId, state.sourceMatch)
    val media = state.view.mediaById(match?.mediaId ?: mediaId)
    val media3TrackAvailable = remember(media) { media?.let(::media3SourceTrackAvailable) ?: true }
    val playback = rememberSourcePlayback(playbackUri(media, media3TrackAvailable))
    LaunchedEffect(programPlaying) { if (programPlaying) playback.player.pause() }
    LaunchedEffect(playback.playing) { if (playback.playing) onPlay() }
    val marksStore = viewModel<SourceMarksViewModel>()
    val timeline: PreviewViewModel = viewModel()
    if (media == null) {
        Box(modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(stringResource(R.string.viewer_no_source))
        }
    } else {
        SourceMonitor(
            editor,
            media,
            state.view.frameRate,
            playback,
            marksStore,
            timeline,
            match,
            media3TrackAvailable,
            modifier,
        )
    }
}

@Composable
private fun SourceMonitor(
    editor: EditorViewModel,
    media: Media,
    frameRate: Float,
    playback: SourcePlayback,
    marksStore: SourceMarksViewModel,
    timeline: PreviewViewModel,
    match: SourceMatch?,
    media3TrackAvailable: Boolean,
    modifier: Modifier,
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val status = rememberViewerStatus(state.view, ViewerInput(source = true))
    val inputInterpretationUnapplied = media.inputOverride != null || media.acceptedInput != null ||
        state.selectedClip?.let { it.mediaId == media.id && it.inputOverride != null } == true
    val frameUs = frameDurationUs(frameRate)
    val durationUs = media.durationUs.takeIf { it > 0L } ?: playback.durationUs
    val marks = marksStore.marksFor(media.id)
    val invalidRange = stringResource(R.string.viewer_invalid_range)
    val edits = SourceMonitorEdits(editor, playback, timeline, media, marks, frameUs, durationUs, marksStore, invalidRange)
    LaunchedEffect(match?.requestId) {
        match?.let { playback.seekTo(snapToFrame(it.positionUs, frameUs).coerceAtLeast(0L)) }
    }
    Column(modifier.fillMaxSize().focusable().onKeyEvent { handleSourceKey(it, edits) }) {
        SourceHeader(media.name, marks, durationUs, frameRate)
        SourceSurface(
            playback,
            media,
            status,
            state.proxyWarnings.media[media.id],
            inputInterpretationUnapplied,
            media3TrackAvailable,
            Modifier.weight(1f).fillMaxWidth(),
        )
        SourceRangeLane(marks, playback.positionUs, durationUs, frameUs, edits::setMarks, playback::seekTo)
        SourceControls(playback, marks, frameRate, edits)
    }
}

@Composable
private fun SourceSurface(
    playback: SourcePlayback,
    media: Media,
    status: ViewerStatus,
    proxyWarning: ProxyStatus?,
    inputInterpretationUnapplied: Boolean,
    media3TrackAvailable: Boolean,
    modifier: Modifier,
) {
    Box(modifier = modifier, contentAlignment = Alignment.Center) {
        PlayerSurface(player = playback.player, modifier = Modifier.fillMaxSize())
        if (media.offline) {
            Text(stringResource(R.string.viewer_source_offline), style = MaterialTheme.typography.titleMedium)
        }
        if (!media3TrackAvailable) {
            Text(stringResource(R.string.source_track_media3_unavailable), style = MaterialTheme.typography.titleMedium)
        }
        Column(
            modifier = Modifier.align(Alignment.TopStart).padding(8.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            ViewerStatusLine(status, proxyWarning = proxyWarning)
            if (inputInterpretationUnapplied) SourceInterpretationNotice()
        }
    }
}

@Composable
private fun SourceInterpretationNotice() {
    Surface(
        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(R.string.source_view_interpretation_not_applied),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
        )
    }
}

@Composable
private fun SourceRangeLane(
    marks: SourceMarks,
    positionUs: Long,
    durationUs: Long,
    frameUs: Long,
    onMarksChange: (SourceMarks) -> Unit,
    onSeek: (Long) -> Unit,
) {
    val currentMarks by rememberUpdatedState(marks)
    val currentChange by rememberUpdatedState(onMarksChange)
    val currentSeek by rememberUpdatedState(onSeek)
    val colors = MaterialTheme.colorScheme
    val description = stringResource(R.string.source_range_lane)
    Canvas(
        modifier = Modifier
            .fillMaxWidth()
            .height(RANGE_LANE_HEIGHT)
            .padding(horizontal = 12.dp)
            .rangeLaneSemantics(description, positionUs, durationUs, frameUs, onSeek)
            .pointerInput(durationUs, frameUs) {
                awaitEachGesture {
                    val down = awaitFirstDown()
                    val lane = RangeLane(size.width.toFloat(), durationUs, frameUs, currentMarks)
                    val handle = lane.handleAt(down.position.x, HANDLE_REACH.toPx())
                    val drag: (Float) -> Unit = { x ->
                        if (handle == null) currentSeek(lane.seekTimeAt(x)) else currentChange(lane.dragTo(handle, x))
                    }
                    drag(down.position.x)
                    trackPointer(down.id, drag)
                }
            },
    ) {
        drawRangeLane(marks, positionUs, durationUs, frameUs, colors)
    }
}

private fun Modifier.rangeLaneSemantics(
    description: String,
    positionUs: Long,
    durationUs: Long,
    frameUs: Long,
    onSeek: (Long) -> Unit,
): Modifier = semantics {
    contentDescription = description
    progressBarRangeInfo = ProgressBarRangeInfo(fractionOfDuration(positionUs, durationUs), 0f..1f)
    setProgress { fraction ->
        onSeek(snapToFrame((fraction.coerceIn(0f, 1f) * durationUs).toLong(), frameUs))
        true
    }
}

private suspend fun AwaitPointerEventScope.trackPointer(pointerId: PointerId, onMove: (Float) -> Unit) {
    while (true) {
        val change = awaitPointerEvent().changes.firstOrNull { it.id == pointerId } ?: return
        if (!change.pressed) return
        change.consume()
        onMove(change.position.x)
    }
}

private fun DrawScope.drawRangeLane(
    marks: SourceMarks,
    positionUs: Long,
    durationUs: Long,
    frameUs: Long,
    colors: ColorScheme,
) {
    val lane = RangeLane(size.width, durationUs, frameUs, marks)
    val inX = lane.xOf(marks.inOr())
    val outX = lane.xOf(marks.outOr(durationUs))
    val inset = RANGE_BAR_INSET.toPx()
    val barHeight = size.height - 2 * inset
    drawRoundRect(
        color = colors.surfaceVariant,
        topLeft = Offset(0f, inset),
        size = Size(size.width, barHeight),
        cornerRadius = CornerRadius(inset),
    )
    drawRect(
        color = colors.primaryContainer,
        topLeft = Offset(inX, inset),
        size = Size((outX - inX).coerceAtLeast(0f), barHeight),
    )
    val handleWidth = HANDLE_WIDTH.toPx()
    listOf(inX, outX).forEach { x ->
        drawRect(
            color = colors.primary,
            topLeft = Offset(x - handleWidth / 2, 0f),
            size = Size(handleWidth, size.height),
        )
    }
    val playheadX = lane.xOf(positionUs)
    drawLine(
        color = colors.tertiary,
        start = Offset(playheadX, 0f),
        end = Offset(playheadX, size.height),
        strokeWidth = PLAYHEAD_WIDTH.toPx(),
    )
}

private fun handleSourceKey(event: KeyEvent, edits: SourceMonitorEdits): Boolean {
    if (event.type != KeyEventType.KeyDown) return false
    when (event.key) {
        Key.Spacebar -> edits.togglePlay()
        Key.I -> edits.markIn()
        Key.O -> edits.markOut()
        Key.Comma -> edits.insertAtPlayhead()
        Key.Period -> edits.overwriteAtPlayhead()
        Key.DirectionLeft -> edits.stepFrame(-1)
        Key.DirectionRight -> edits.stepFrame(1)
        else -> return false
    }
    return true
}
