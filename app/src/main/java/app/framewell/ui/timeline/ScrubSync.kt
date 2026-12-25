package app.framewell.ui.timeline

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import app.framewell.ui.viewer.PreviewViewModel
import kotlin.math.abs
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch

@Composable
fun ScrubSync(ts: TimelineState, preview: PreviewViewModel, actions: TimelineActions) {
    LaunchedEffect(ts, preview, actions) {
        coroutineScope {
            launch { preview.positionUs.collect { followPlayhead(ts, it) } }
            launch { snapshotFlow { ts.scroll.value }.drop(1).collect { scrolled(ts, preview, actions, it) } }
        }
    }
}

private suspend fun followPlayhead(ts: TimelineState, timeUs: Long) {
    if (ts.isScrubEcho(timeUs)) return
    val target = ts.scrollForUs(timeUs)
    if (abs(target - ts.scroll.value) >= 1) ts.scrollProgrammatically(target)
}

private fun scrolled(ts: TimelineState, preview: PreviewViewModel, actions: TimelineActions, scrollPx: Int) {
    if (ts.isFollowing(scrollPx)) return
    if (preview.playing.value) preview.pause()
    val target = actions.clampToTimeline(ts.centreUs())
    if (abs(target - preview.positionUs.value) >= ts.spanPxToUs(1f)) {
        ts.expectScrubEcho(target)
        actions.seek(target)
    }
}
