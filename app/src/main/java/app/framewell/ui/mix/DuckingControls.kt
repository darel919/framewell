package app.framewell.ui.mix

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Ducking
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.model.TrackRole
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.formatDecimal

private val THRESHOLD_RANGE = -60f..0f
private val AMOUNT_RANGE = -40f..0f
private val ATTACK_RANGE = 1f..500f
private val RELEASE_RANGE = 10f..2000f

@Composable
fun DuckingControls(track: Track, project: Project, onEdit: ((Track) -> Track) -> Unit) {
    val sources = project.tracks.filter { it.kind == TrackKind.audio && it.id != track.id }
    Text(stringResource(R.string.mix_ducking), style = MaterialTheme.typography.labelLarge)
    val ducking = track.ducking
    if (ducking == null) {
        TextButton(
            onClick = { onEdit { it.copy(ducking = Ducking(sourceTrackId = defaultSourceId(sources))) } },
            enabled = sources.isNotEmpty(),
        ) {
            Text(stringResource(R.string.mix_ducking_enable))
        }
        if (sources.isEmpty()) Text(stringResource(R.string.mix_ducking_no_source), style = MaterialTheme.typography.bodySmall)
        return
    }
    SourcePicker(sources, ducking.sourceTrackId) { id -> onEdit { it.updateDucking { d -> d.copy(sourceTrackId = id) } } }
    DuckingSliders(ducking, onEdit)
    TextButton(onClick = { onEdit { it.copy(ducking = null) } }) {
        Text(stringResource(R.string.mix_ducking_remove))
    }
}

private fun defaultSourceId(sources: List<Track>): String =
    (sources.firstOrNull { it.role == TrackRole.narration } ?: sources.first()).id

@Composable
private fun DuckingSliders(ducking: Ducking, onEdit: ((Track) -> Track) -> Unit) {
    ParamSlider(
        label = stringResource(R.string.mix_ducking_threshold),
        value = ducking.thresholdDb,
        range = THRESHOLD_RANGE,
        format = ::formatDecimal,
        onCommit = { v -> onEdit { it.updateDucking { d -> d.copy(thresholdDb = v) } } },
    )
    ParamSlider(
        label = stringResource(R.string.mix_ducking_amount),
        value = ducking.amountDb,
        range = AMOUNT_RANGE,
        format = ::formatDecimal,
        onCommit = { v -> onEdit { it.updateDucking { d -> d.copy(amountDb = v) } } },
    )
    ParamSlider(
        label = stringResource(R.string.mix_ducking_attack),
        value = ducking.attackMs,
        range = ATTACK_RANGE,
        format = ::formatDecimal,
        onCommit = { v -> onEdit { it.updateDucking { d -> d.copy(attackMs = v) } } },
    )
    ParamSlider(
        label = stringResource(R.string.mix_ducking_release),
        value = ducking.releaseMs,
        range = RELEASE_RANGE,
        format = ::formatDecimal,
        onCommit = { v -> onEdit { it.updateDucking { d -> d.copy(releaseMs = v) } } },
    )
}

@Composable
private fun SourcePicker(sources: List<Track>, selectedId: String, onSelect: (String) -> Unit) {
    Text(stringResource(R.string.mix_ducking_source), style = MaterialTheme.typography.bodySmall)
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        sources.forEach { source ->
            FilterChip(
                selected = source.id == selectedId,
                onClick = { onSelect(source.id) },
                label = { Text(source.name) },
            )
        }
    }
}

private fun Track.updateDucking(change: (Ducking) -> Ducking): Track = copy(ducking = ducking?.let(change))
