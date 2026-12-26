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
import app.framewell.model.Clip
import kotlin.math.max
import kotlin.math.roundToInt

enum class EditTool { Select, Ripple, Roll, Slip, Slide }

private const val MICROS_PER_SECOND = 1_000_000f
const val DEFAULT_PX_PER_SECOND = 60f
private const val MIN_PX_PER_SECOND = 2f
private const val MAX_PX_PER_SECOND = 800f

@Stable
class TimelineState(val scroll: ScrollState) {
    var pxPerSecond by mutableFloatStateOf(DEFAULT_PX_PER_SECOND)
        private set
    var viewportPx by mutableIntStateOf(0)
        private set
    var leadPx by mutableFloatStateOf(0f)
        private set
    var tool by mutableStateOf(EditTool.Select)
    var snapping by mutableStateOf(true)
    var linkedSelection by mutableStateOf(true)
    var selectForward by mutableStateOf(false)
    var markerColorIndex by mutableIntStateOf(0)
    var selectedIds by mutableStateOf<Set<String>>(emptySet())
    var rangeMarks by mutableStateOf(RangeMarks())
    var attributeClipboard by mutableStateOf<Clip?>(null)
    var attributeChooserOpen by mutableStateOf(false)
    var drag by mutableStateOf<DragPreview?>(null)
    var busy by mutableStateOf(false)
    private var pendingScrollPx: Int? = null
    private var followedScrollPx = 0
    private var scrubEchoUs: Long? = null

    fun usToPx(us: Long): Float = spanPx(us) + leadPx

    fun pxToUs(px: Float): Long = spanPxToUs(px - leadPx)

    fun spanPx(us: Long): Float = us * pxPerSecond / MICROS_PER_SECOND

    fun spanPxToUs(px: Float): Long = (px * MICROS_PER_SECOND / pxPerSecond).toLong()

    fun updateViewport(widthPx: Int) {
        if (widthPx == viewportPx) return
        val centre = centreUs()
        viewportPx = widthPx
        leadPx = timelineLeadPx(widthPx)
        pendingScrollPx = scrollForUs(centre)
    }

    fun zoomAroundCentre(factor: Float) {
        val next = (pxPerSecond * factor).coerceIn(MIN_PX_PER_SECOND, MAX_PX_PER_SECOND)
        if (next == pxPerSecond) return
        val centre = centreUs()
        pxPerSecond = next
        pendingScrollPx = scrollForUs(centre)
    }

    fun takePendingScroll(): Int? = pendingScrollPx.also { pendingScrollPx = null }

    fun contentWidthPx(durationUs: Long): Float = max(spanPx(durationUs) + 2f * leadPx, viewportPx.toFloat())

    fun visibleStartPx(): Float = scroll.value.toFloat()

    fun visibleEndPx(): Float = (scroll.value + viewportPx).toFloat()

    fun centreUs(): Long = pxToUs(scroll.value + viewportPx / 2f)

    fun scrollForUs(timeUs: Long): Int = (usToPx(timeUs) - viewportPx / 2f).roundToInt().coerceAtLeast(0)

    fun isFollowing(scrollPx: Int): Boolean = scrollPx == followedScrollPx

    fun expectScrubEcho(timeUs: Long) {
        scrubEchoUs = timeUs
    }

    fun isScrubEcho(timeUs: Long): Boolean = timeUs == scrubEchoUs

    suspend fun scrollProgrammatically(targetPx: Int) {
        followedScrollPx = targetPx.coerceAtLeast(0)
        scroll.scrollTo(followedScrollPx)
        followedScrollPx = scroll.value
    }
}

@Composable
fun rememberTimelineState(): TimelineState {
    val scroll = rememberScrollState()
    return remember(scroll) { TimelineState(scroll) }
}
