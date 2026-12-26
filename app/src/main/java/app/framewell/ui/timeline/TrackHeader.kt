package app.framewell.ui.timeline

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Headphones
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.LockOpen
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.VolumeOff
import androidx.compose.material.icons.filled.VolumeUp
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.model.TrackRole
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.viewer.MeterBar
import app.framewell.ui.viewer.TipIconButton
import app.framewell.ui.viewer.rememberTrackLevelDb
import app.framewell.ui.viewer.trackRoleLabelRes

private val HEADER_WIDTH = 200.dp
private val METER_HEIGHT = 8.dp

@Composable
fun TrackHeader(track: Track, project: Project, playhead: State<Long>, selected: Boolean, actions: TimelineActions) {
    val background = if (selected) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainer
    Column(
        modifier = Modifier
            .dimWhenInactive(project, track)
            .width(HEADER_WIDTH)
            .height(track.displayHeight())
            .heightIn(min = MIN_TOUCH_TARGET)
            .background(background)
            .clickable { actions.tapTrack(track) }
            .padding(horizontal = 6.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            TrackTitle(track, Modifier.weight(1f))
            TrackMenu(track, actions)
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            TipIconButton(
                icon = if (track.locked) Icons.Filled.Lock else Icons.Filled.LockOpen,
                label = stringResource(R.string.timeline_track_lock),
                onClick = { actions.updateTrack(track.copy(locked = !track.locked)) },
                selected = track.locked,
            )
            TrackSwitches(track, actions)
            if (track.kind == TrackKind.audio) {
                TrackMeter(project, track, playhead, Modifier.weight(1f).height(METER_HEIGHT))
            }
        }
    }
}

@Composable
private fun TrackMeter(project: Project, track: Track, playhead: State<Long>, modifier: Modifier) {
    val level = rememberTrackLevelDb(project, track, playhead.value)
    MeterBar(levelDb = level, modifier = modifier)
}

@Composable
private fun TrackSwitches(track: Track, actions: TimelineActions) {
    if (track.kind == TrackKind.video) {
        TipIconButton(
            icon = if (track.mute) Icons.Filled.VisibilityOff else Icons.Filled.Visibility,
            label = stringResource(if (track.mute) R.string.timeline_track_show else R.string.timeline_track_hide),
            onClick = { actions.updateTrack(track.copy(mute = !track.mute)) },
            selected = track.mute,
        )
    } else {
        TipIconButton(
            icon = Icons.Filled.Headphones,
            label = stringResource(R.string.timeline_track_solo),
            onClick = { actions.updateTrack(track.copy(solo = !track.solo)) },
            selected = track.solo,
        )
        TipIconButton(
            icon = if (track.mute) Icons.Filled.VolumeOff else Icons.Filled.VolumeUp,
            label = stringResource(if (track.mute) R.string.timeline_track_enable else R.string.timeline_track_disable),
            onClick = { actions.updateTrack(track.copy(mute = !track.mute)) },
            selected = track.mute,
        )
    }
}

@Composable
private fun TrackTitle(track: Track, modifier: Modifier) {
    Column(modifier) {
        Text(track.name, style = MaterialTheme.typography.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(
            text = stringResource(trackRoleLabelRes(track.role)),
            style = MaterialTheme.typography.labelSmall,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun TrackMenu(track: Track, actions: TimelineActions) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TipIconButton(
            icon = Icons.Filled.MoreVert,
            label = stringResource(R.string.timeline_track_menu),
            onClick = { expanded = true },
        )
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            TrackMenuItems(track, actions) { expanded = false }
        }
    }
}

@Composable
private fun TrackMenuItems(track: Track, actions: TimelineActions, onDone: () -> Unit) {
    TrackRole.entries.forEach { role ->
        DropdownMenuItem(
            text = { Text(stringResource(trackRoleLabelRes(role))) },
            onClick = {
                actions.updateTrack(track.copy(role = role))
                onDone()
            },
        )
    }
    HorizontalDivider()
    DropdownMenuItem(
        text = { Text(stringResource(R.string.timeline_track_taller)) },
        onClick = {
            actions.updateTrack(track.resized(TRACK_HEIGHT_STEP_DP))
            onDone()
        },
    )
    DropdownMenuItem(
        text = { Text(stringResource(R.string.timeline_track_shorter)) },
        onClick = {
            actions.updateTrack(track.resized(-TRACK_HEIGHT_STEP_DP))
            onDone()
        },
    )
    HorizontalDivider()
    DropdownMenuItem(
        text = { Text(stringResource(R.string.timeline_track_remove)) },
        onClick = {
            actions.removeTrack(track)
            onDone()
        },
    )
}

private fun Track.resized(deltaDp: Int): Track =
    copy(height = (height + deltaDp).coerceIn(MIN_TRACK_HEIGHT_DP, MAX_TRACK_HEIGHT_DP))
