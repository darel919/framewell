package app.framewell.ui.timeline.keyframes

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ui.timeline.RULER_HEIGHT
import app.framewell.ui.timeline.keyframes.lane.KeyframeRuler
import app.framewell.ui.timeline.keyframes.row.PropertyRow
import app.framewell.ui.viewer.formatClock

@Composable
internal fun KeyframeList(context: KeyframeContext) {
    Column(Modifier.fillMaxSize()) {
        KeyframeHeader(context)
        LazyColumn(Modifier.weight(1f)) {
            keyframeGroups.forEach { group ->
                item(key = group.title) { GroupTitle(group.title) }
                items(group.properties, key = { it.name }) { property ->
                    PropertyRow(context, property)
                }
            }
        }
    }
}

@Composable
private fun KeyframeHeader(context: KeyframeContext) {
    Column(Modifier.fillMaxWidth()) {
        Text(
            text = stringResource(R.string.keyframes_playhead, formatClock(context.clipTimeUs)),
            style = MaterialTheme.typography.labelMedium,
            textAlign = TextAlign.End,
            modifier = Modifier.fillMaxWidth(),
        )
        Row(Modifier.fillMaxWidth().height(RULER_HEIGHT)) {
            Spacer(Modifier.width(KEYFRAME_TOUCH))
            KeyframeRuler(context, Modifier.weight(1f))
            Spacer(Modifier.width(KEYFRAME_TOUCH))
        }
    }
}

@Composable
private fun GroupTitle(@StringRes title: Int) {
    Text(
        text = stringResource(title),
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 12.dp, bottom = 4.dp),
    )
}
