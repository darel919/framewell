package app.framewell.ui.viewer

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.model.Media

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
    val media = state.view.mediaById(mediaId)
    val playback = rememberSourcePlayback(playbackUri(media))
    LaunchedEffect(programPlaying) { if (programPlaying) playback.player.pause() }
    LaunchedEffect(playback.playing) { if (playback.playing) onPlay() }
    val marksStore = viewModel<SourceMarksViewModel>()
    if (media == null) {
        Box(modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(stringResource(R.string.viewer_no_source))
        }
    } else {
        SourceMonitor(editor, media, state.view.frameRate, playback, marksStore, modifier)
    }
}

@Composable
private fun SourceMonitor(
    editor: EditorViewModel,
    media: Media,
    frameRate: Float,
    playback: SourcePlayback,
    marksStore: SourceMarksViewModel,
    modifier: Modifier,
) {
    val frameUs = frameDurationUs(frameRate)
    val durationUs = media.durationUs.takeIf { it > 0L } ?: playback.durationUs
    val marks = marksStore.marksFor(media.id)
    val invalidRange = stringResource(R.string.viewer_invalid_range)
    val edits = SourceMonitorEdits(editor, playback, media, marks, frameUs, durationUs, marksStore, invalidRange)
    Column(modifier.fillMaxSize().focusable().onKeyEvent { handleSourceKey(it, edits) }) {
        SourceHeader(media.name, marks, durationUs, frameRate)
        SourceSurface(playback, media, Modifier.weight(1f).fillMaxWidth())
        SourceRangeLane(marks, playback.positionUs, durationUs, frameUs, edits::setMarks, playback::seekTo)
        SourceControls(playback, marks, frameRate, edits)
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
            .semantics { contentDescription = description }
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

internal class SourceMonitorEdits(
    private val editor: EditorViewModel,
    private val playback: SourcePlayback,
    private val media: Media,
    private val marks: SourceMarks,
    private val frameUs: Long,
    private val durationUs: Long,
    private val marksStore: SourceMarksViewModel,
    private val invalidRange: String,
) {
    fun togglePlay() = playback.togglePlayback()

    fun stepFrame(direction: Int) = playback.stepFrame(direction, frameUs)

    fun setMarks(next: SourceMarks) = marksStore.set(media.id, next)

    fun markIn() = setMarks(marks.withIn(playheadUs()))

    fun markOut() = setMarks(marks.withOut(playheadUs()))

    fun clear() = setMarks(SourceMarks())

    fun playRange() {
        if (hasValidRange()) playback.playRange(marks.inOr(), marks.outOr(durationUs)) else rejectRange()
    }

    fun insert() {
        when {
            durationUs <= 0L -> editor.insertIntoTimeline(media.id)
            hasValidRange() -> editor.insertIntoTimeline(
                media.id,
                sourceInUs = marks.inOr(),
                durationUs = marks.lengthUs(durationUs),
            )
            else -> rejectRange()
        }
    }

    private fun hasValidRange(): Boolean = marks.lengthUs(durationUs) > 0L

    private fun rejectRange() = editor.post(UserMessage.Toast(invalidRange))

    private fun playheadUs(): Long = snapToFrame(playback.positionUs, frameUs).coerceIn(0L, durationUs)
}

private fun handleSourceKey(event: KeyEvent, edits: SourceMonitorEdits): Boolean {
    if (event.type != KeyEventType.KeyDown) return false
    when (event.key) {
        Key.Spacebar -> edits.togglePlay()
        Key.I -> edits.markIn()
        Key.O -> edits.markOut()
        Key.DirectionLeft -> edits.stepFrame(-1)
        Key.DirectionRight -> edits.stepFrame(1)
        else -> return false
    }
    return true
}
