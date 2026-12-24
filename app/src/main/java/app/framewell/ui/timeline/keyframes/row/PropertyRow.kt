package app.framewell.ui.timeline.keyframes.row

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material.icons.filled.Timer
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import app.framewell.R
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.ui.timeline.keyframes.KEYFRAME_TOUCH
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.KeyframeIconButton
import app.framewell.ui.timeline.keyframes.LANE_HEIGHT
import app.framewell.ui.timeline.keyframes.DiamondGlyph
import app.framewell.ui.timeline.keyframes.indexNear
import app.framewell.ui.timeline.keyframes.keysOf
import app.framewell.ui.timeline.keyframes.labelRes
import app.framewell.ui.timeline.keyframes.nextIndex
import app.framewell.ui.timeline.keyframes.previousIndex
import app.framewell.ui.timeline.keyframes.range
import app.framewell.ui.timeline.keyframes.rememberValueAt
import app.framewell.ui.timeline.keyframes.setValueAtPlayhead
import app.framewell.ui.timeline.keyframes.toggleAnimation
import app.framewell.ui.timeline.keyframes.toggleKeyAtPlayhead
import app.framewell.ui.timeline.keyframes.detail.PropertyDetail
import app.framewell.ui.timeline.keyframes.lane.KeyframeLane

@Composable
internal fun PropertyRow(context: KeyframeContext, property: Animatable) {
    val keys = context.clip.keysOf(property)
    val base = property.read(context.clip.transform)
    val value = rememberValueAt(keys, base, context.clipTimeUs)
    val expanded = context.ui.expanded == property
    Column(Modifier.fillMaxWidth()) {
        PropertyHeaderLine(context, property, keys, value, expanded)
        PropertyLaneLine(context, property, keys)
        if (expanded) {
            PropertyDetail(context, property, keys, base)
        }
        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
    }
}

@Composable
private fun PropertyHeaderLine(
    context: KeyframeContext,
    property: Animatable,
    keys: List<Keyframe>,
    value: Float,
    expanded: Boolean,
) {
    val clipId = context.clip.id
    val animated = keys.isNotEmpty()
    val onPlayhead = keys.indexNear(context.clipTimeUs, context.frameUs / 2) != null
    Row(
        modifier = Modifier.fillMaxWidth().height(KEYFRAME_TOUCH),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KeyframeIconButton(
            label = stringResource(if (animated) R.string.keyframes_stop_animating else R.string.keyframes_animate),
            selected = animated,
            onClick = {
                context.editor.toggleAnimation(clipId, property, context.clipTimeUs)
                context.ui.clearSelection()
            },
        ) {
            Icon(Icons.Filled.Timer, contentDescription = null)
        }
        PropertyName(property, expanded, Modifier.weight(1f)) { context.ui.toggleExpanded(property) }
        KeyframeIconButton(
            label = stringResource(if (onPlayhead) R.string.keyframes_remove_at_playhead else R.string.keyframe_add),
            onClick = {
                context.editor.toggleKeyAtPlayhead(clipId, property, context.clipTimeUs, context.frameUs)
                context.ui.clearSelection()
            },
        ) {
            DiamondGlyph(filled = onPlayhead)
        }
        PropertyValueField(
            label = stringResource(property.labelRes()),
            value = value,
            range = property.range(),
            onCommit = { context.editor.setValueAtPlayhead(clipId, property, context.clipTimeUs, context.frameUs, it) },
        )
    }
}

@Composable
private fun PropertyName(property: Animatable, expanded: Boolean, modifier: Modifier, onClick: () -> Unit) {
    val description = stringResource(if (expanded) R.string.keyframes_collapse else R.string.keyframes_expand)
    Row(
        modifier = modifier
            .height(KEYFRAME_TOUCH)
            .clickable(role = Role.Button, onClickLabel = description, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = stringResource(property.labelRes()),
            style = MaterialTheme.typography.labelLarge,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        Icon(if (expanded) Icons.Filled.ExpandLess else Icons.Filled.ExpandMore, contentDescription = null)
    }
}

@Composable
private fun PropertyLaneLine(context: KeyframeContext, property: Animatable, keys: List<Keyframe>) {
    val tolerance = context.frameUs / 2
    val previous = keys.previousIndex(context.clipTimeUs, tolerance)
    val next = keys.nextIndex(context.clipTimeUs, tolerance)
    Row(
        modifier = Modifier.fillMaxWidth().height(LANE_HEIGHT),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KeyframeIconButton(
            label = stringResource(R.string.keyframes_previous),
            enabled = previous != null,
            onClick = { previous?.let { context.seek(keys[it].timeUs) } },
        ) {
            Icon(Icons.Filled.SkipPrevious, contentDescription = null)
        }
        KeyframeLane(context, property, keys, Modifier.weight(1f))
        KeyframeIconButton(
            label = stringResource(R.string.keyframes_next),
            enabled = next != null,
            onClick = { next?.let { context.seek(keys[it].timeUs) } },
        ) {
            Icon(Icons.Filled.SkipNext, contentDescription = null)
        }
    }
}
