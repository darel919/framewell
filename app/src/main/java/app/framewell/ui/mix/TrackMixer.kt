package app.framewell.ui.mix

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.MeterBar
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.formatDecimal
import app.framewell.ui.viewer.rememberTrackLevelDb
import app.framewell.ui.viewer.trackRoleLabelRes

private val GAIN_RANGE = -60f..12f
private val PAN_RANGE = -1f..1f
private val METER_HEIGHT = 8.dp

@Composable
fun TrackMixer(project: Project, preview: PreviewViewModel, editor: EditorViewModel) {
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    Text(stringResource(R.string.mix_tracks), style = MaterialTheme.typography.labelLarge)
    project.tracks.filter { it.kind == TrackKind.audio }.forEach { track ->
        TrackMixRow(track, project, playheadUs) { transform -> editor.editTrack(track.id, transform) }
    }
}

@Composable
private fun TrackMixRow(track: Track, project: Project, playheadUs: Long, onEdit: ((Track) -> Track) -> Unit) {
    val level = rememberTrackLevelDb(project, track, playheadUs)
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(track.name, style = MaterialTheme.typography.labelMedium, modifier = Modifier.weight(1f))
            Text(stringResource(trackRoleLabelRes(track.role)), style = MaterialTheme.typography.bodySmall)
        }
        MeterBar(levelDb = level, modifier = Modifier.fillMaxWidth().height(METER_HEIGHT))
        ParamSlider(
            label = stringResource(R.string.mix_track_gain),
            value = track.gainDb,
            range = GAIN_RANGE,
            format = ::formatDecimal,
            onCommit = { value -> onEdit { it.copy(gainDb = value) } },
        )
        ParamSlider(
            label = stringResource(R.string.mix_track_pan),
            value = track.pan,
            range = PAN_RANGE,
            format = ::formatDecimal,
            onCommit = { value -> onEdit { it.copy(pan = value) } },
        )
    }
}
