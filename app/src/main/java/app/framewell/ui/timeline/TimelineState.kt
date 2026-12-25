package app.framewell.ui.timeline

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import kotlin.math.max
import kotlin.math.roundToInt

enum class EditTool { Select, Ripple, Roll, Slip, Slide }

fun EditTool.trimMode(): TrimMode = when (this) {
    EditTool.Ripple -> TrimMode.ripple
    EditTool.Roll -> TrimMode.roll
    EditTool.Select, EditTool.Slip, EditTool.Slide -> TrimMode.normal
}

private const val MICROS_PER_SECOND = 1_000_000f
const val DEFAULT_PX_PER_SECOND = 60f
private const val MIN_PX_PER_SECOND = 2f
private const val MAX_PX_PER_SECOND = 800f
private const val ZOOM_ANCHOR_DIVISOR = 4f

@Stable
class TimelineState(val scroll: ScrollState) {
    var pxPerSecond by mutableFloatStateOf(DEFAULT_PX_PER_SECOND)
        private set
    var viewportPx by mutableIntStateOf(0)
    var tool by mutableStateOf(EditTool.Select)
    var snapping by mutableStateOf(true)
    var linkedSelection by mutableStateOf(true)
    var selectForward by mutableStateOf(false)
    var markerColorIndex by mutableIntStateOf(0)
    var selectedIds by mutableStateOf<Set<String>>(emptySet())
    var rangeMarks by mutableStateOf(RangeMarks())
    var attributeClipboard by mutableStateOf<Clip?>(null)
    var attributeChooserOpen by mutableStateOf(false)
    var drag by mutableStateOf<ClipDrag?>(null)
    var busy by mutableStateOf(false)
    private var pendingScrollPx: Int? = null

    fun usToPx(us: Long): Float = us * pxPerSecond / MICROS_PER_SECOND

    fun pxToUs(px: Float): Long = (px * MICROS_PER_SECOND / pxPerSecond).toLong()

    fun zoomAround(factor: Float, anchorPx: Float) {
        val before = pxPerSecond
        zoomBy(factor)
        val ratio = pxPerSecond / before
        pendingScrollPx = ((scroll.value + anchorPx) * ratio - anchorPx).roundToInt().coerceAtLeast(0)
    }

    fun takePendingScroll(): Int? = pendingScrollPx.also { pendingScrollPx = null }

    fun fitTo(durationUs: Long) {
        if (viewportPx <= 0 || durationUs <= 0L) return
        pxPerSecond = (viewportPx * MICROS_PER_SECOND / durationUs).coerceIn(MIN_PX_PER_SECOND, MAX_PX_PER_SECOND)
        pendingScrollPx = 0
    }

    private fun zoomBy(factor: Float) {
        pxPerSecond = (pxPerSecond * factor).coerceIn(MIN_PX_PER_SECOND, MAX_PX_PER_SECOND)
    }

    fun contentWidthPx(durationUs: Long): Float = max(usToPx(durationUs), viewportPx.toFloat())

    fun visibleStartPx(): Float = scroll.value.toFloat()

    fun visibleEndPx(): Float = (scroll.value + viewportPx).toFloat()

    suspend fun keepVisible(timeUs: Long) {
        val x = usToPx(timeUs)
        if (x >= visibleStartPx() && x <= visibleEndPx()) return
        scroll.scrollTo((x - viewportPx / ZOOM_ANCHOR_DIVISOR).roundToInt().coerceAtLeast(0))
    }
}

@Composable
fun rememberTimelineState(): TimelineState {
    val scroll = rememberScrollState()
    return remember(scroll) { TimelineState(scroll) }
}
