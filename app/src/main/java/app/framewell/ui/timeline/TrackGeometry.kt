package app.framewell.ui.timeline

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.framewell.model.Track

internal const val MIN_TRACK_HEIGHT_DP = 96
internal const val MAX_TRACK_HEIGHT_DP = 200
internal const val TRACK_HEIGHT_STEP_DP = 16

fun Track.displayHeight(): Dp = height.coerceIn(MIN_TRACK_HEIGHT_DP, MAX_TRACK_HEIGHT_DP).dp

@Stable
class TrackGeometry(val tracks: List<Track>, private val tops: FloatArray) {
    fun rowTop(index: Int): Float = tops[index]

    fun rowHeight(index: Int): Float = tops[index + 1] - tops[index]

    fun indexOf(trackId: String): Int = tracks.indexOfFirst { it.id == trackId }

    fun indexAt(y: Float): Int {
        if (tracks.isEmpty()) return -1
        var low = 0
        var high = tracks.lastIndex
        while (low < high) {
            val mid = (low + high + 1) / 2
            if (tops[mid] <= y) low = mid else high = mid - 1
        }
        return low
    }
}

@Composable
fun rememberTrackGeometry(tracks: List<Track>): TrackGeometry {
    val density = LocalDensity.current
    return remember(tracks, density) {
        val tops = FloatArray(tracks.size + 1)
        tracks.forEachIndexed { index, track ->
            tops[index + 1] = tops[index] + with(density) { track.displayHeight().toPx() }
        }
        TrackGeometry(tracks, tops)
    }
}
