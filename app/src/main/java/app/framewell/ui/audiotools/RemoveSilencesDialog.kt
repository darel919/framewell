package app.framewell.ui.audiotools

import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.audio.analysis.AudioEnvelope
import app.framewell.audio.analysis.CutFollower
import app.framewell.audio.analysis.CutPlan
import app.framewell.audio.analysis.CutTarget
import app.framewell.audio.analysis.SilenceSettings
import app.framewell.audio.analysis.TimeRange
import app.framewell.audio.analysis.detectSilences
import app.framewell.audio.analysis.planSilenceCuts
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.timeline.expandLinked
import app.framewell.ui.viewer.logFailure
import kotlin.math.roundToLong
import kotlinx.coroutines.CancellationException

private val THRESHOLD_RANGE = -60f..-20f
private val MIN_SILENCE_RANGE = 0.2f..2f
private val PADDING_RANGE = 0f..0.5f

private sealed interface EnvelopeLoad {
    data object Loading : EnvelopeLoad
    data class Ready(val envelope: AudioEnvelope) : EnvelopeLoad
    data object Failed : EnvelopeLoad
}

@Composable
internal fun RemoveSilencesDialog(
    project: Project,
    clip: Clip,
    media: Media,
    onApply: (List<Command>) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val load by produceState<EnvelopeLoad>(EnvelopeLoad.Loading, clip, media) {
        value = EnvelopeLoad.Loading
        value = loadEnvelopeOrFail(context, media, clip)
    }
    var settings by remember { mutableStateOf(SilenceSettings.DEFAULT) }
    val ranges = remember(load, settings) { (load as? EnvelopeLoad.Ready)?.let { detectSilences(it.envelope, settings) } }
    val plan = remember(ranges, project, clip) { ranges?.let {
        val targets = cutTargets(project, clip)
        planSilenceCuts(targets, it, cutFollowers(project, targets), project.markers)
    } }
    val commands = (plan as? CutPlan.Ready)?.commands.orEmpty()
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.audiotools_silence_title)) },
        text = { SilenceContent(load, settings, ranges, plan, onSettings = { settings = it }) },
        confirmButton = {
            TextButton(onClick = { onApply(commands) }, enabled = commands.isNotEmpty()) {
                Text(stringResource(R.string.audiotools_silence_action))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun SilenceContent(
    load: EnvelopeLoad,
    settings: SilenceSettings,
    ranges: List<TimeRange>?,
    plan: CutPlan?,
    onSettings: (SilenceSettings) -> Unit,
) {
    when (load) {
        EnvelopeLoad.Loading -> AnalyzingRow()
        EnvelopeLoad.Failed -> Text(stringResource(R.string.audiotools_analysis_failed))
        is EnvelopeLoad.Ready -> Column {
            SilenceControls(settings, onSettings)
            SilenceSummary(ranges.orEmpty(), plan)
        }
    }
}

@Composable
private fun SilenceControls(settings: SilenceSettings, onSettings: (SilenceSettings) -> Unit) {
    ValueSlider(stringResource(R.string.audiotools_threshold), settings.thresholdDb, THRESHOLD_RANGE) {
        onSettings(settings.copy(thresholdDb = it))
    }
    ValueSlider(stringResource(R.string.audiotools_min_silence), settings.minSilenceUs / MICROS_PER_SECOND, MIN_SILENCE_RANGE) {
        onSettings(settings.copy(minSilenceUs = secondsToUs(it)))
    }
    ValueSlider(stringResource(R.string.audiotools_padding), settings.paddingUs / MICROS_PER_SECOND, PADDING_RANGE) {
        onSettings(settings.copy(paddingUs = secondsToUs(it)))
    }
}

@Composable
private fun SilenceSummary(ranges: List<TimeRange>, plan: CutPlan?) {
    val refusal = (plan as? CutPlan.Refused)?.reason
    val text = when {
        refusal != null -> stringResource(refusal.labelRes())
        ranges.isEmpty() -> stringResource(R.string.audiotools_silence_none)
        else -> stringResource(
            R.string.audiotools_silence_summary,
            ranges.size,
            formatSeconds(ranges.sumOf { it.durationUs }),
        )
    }
    Text(text)
}

private fun secondsToUs(seconds: Float): Long = (seconds * MICROS_PER_SECOND).roundToLong()

private fun cutTargets(project: Project, clip: Clip): List<CutTarget> {
    val peers = expandLinked(project, setOf(clip.id), linked = true) - clip.id
    return (listOf(clip.id) + peers).mapNotNull { id ->
        val target = project.clipById(id) ?: return@mapNotNull null
        CutTarget(target, trackLocked = project.trackOfClip(id)?.locked == true)
    }
}

private fun cutFollowers(project: Project, targets: List<CutTarget>): List<CutFollower> {
    val cutTracks = targets.mapNotNull { project.trackOfClip(it.clip.id)?.id }.toSet()
    val endUs = targets.first().clip.endUs
    val later = project.tracks
        .filter { it.id in cutTracks }
        .flatMap { track -> track.clips.filter { it.startUs >= endUs }.map { it.id } }
        .toSet()
    return expandLinked(project, later, linked = true).mapNotNull { id ->
        val track = project.trackOfClip(id)?.takeUnless { it.id in cutTracks } ?: return@mapNotNull null
        val clip = project.clipById(id) ?: return@mapNotNull null
        CutFollower(clip, track.id, track.locked)
    }
}

private suspend fun loadEnvelopeOrFail(context: Context, media: Media, clip: Clip): EnvelopeLoad = try {
    EnvelopeLoad.Ready(loadClipEnvelope(context, media, clip))
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    context.logFailure("Silence analysis failed", error)
    EnvelopeLoad.Failed
}
