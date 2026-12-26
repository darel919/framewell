package app.framewell.ui.timeline

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.DeleteSweep
import androidx.compose.material.icons.filled.Login
import androidx.compose.material.icons.filled.Logout
import androidx.compose.material.icons.filled.SelectAll
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.ui.controls.ToolbarItem

@Composable
internal fun rangeItems(ts: TimelineState, actions: TimelineActions): List<ToolbarItem> {
    val marks = ts.rangeMarks
    val hasSpan = marks.span() != null
    return listOf(
        ToolbarItem(Icons.Filled.Login, stringResource(R.string.timeline_range_in), actions::setRangeIn),
        ToolbarItem(Icons.Filled.Logout, stringResource(R.string.timeline_range_out), actions::setRangeOut),
        ToolbarItem(Icons.Filled.Clear, stringResource(R.string.timeline_range_clear), actions::clearRange, enabled = marks != RangeMarks()),
        ToolbarItem(Icons.Filled.SelectAll, stringResource(R.string.timeline_select_in_range), actions::selectInRange, enabled = hasSpan),
        ToolbarItem(
            Icons.Filled.DeleteSweep,
            stringResource(R.string.timeline_ripple_delete_range),
            actions::rippleDeleteRange,
            enabled = hasSpan,
        ),
    )
}
