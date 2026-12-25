package app.framewell.ui.audiotools

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.audio.analysis.SyncResult
import app.framewell.engine.Command
import app.framewell.model.Project
import app.framewell.ui.timeline.expandLinked
import app.framewell.ui.timeline.moveCommands
import app.framewell.ui.timeline.unlockedClips
import app.framewell.ui.viewer.logFailure
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException

private sealed interface SyncOutcome {
    data object Idle : SyncOutcome
    data object Analyzing : SyncOutcome
    data class Done(val result: SyncResult) : SyncOutcome
    data object Failed : SyncOutcome
}

@Composable
internal fun SyncBySoundDialog(
    project: Project,
    selectedIds: Set<String>,
    primaryId: String?,
    onApply: (List<Command>) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val candidates = remember(project) { audioCandidates(project) }
    val initial = remember(project) { initialPair(candidates, selectedIds, primaryId) }
    var referenceId by remember { mutableStateOf(initial.first) }
    var targetId by remember { mutableStateOf(initial.second) }
    val reference = candidates.firstOrNull { it.clip.id == referenceId }
    val target = candidates.firstOrNull { it.clip.id == targetId }
    val outcome by produceState<SyncOutcome>(SyncOutcome.Idle, reference, target) {
        value = SyncOutcome.Idle
        val ref = reference ?: return@produceState
        val tgt = target ?: return@produceState
        if (ref.track.id == tgt.track.id) return@produceState
        value = SyncOutcome.Analyzing
        value = runSync(context, ref, tgt)
    }
    val locked = remember(project, target) { target != null && isLocked(project, target.clip.id) }
    val commands = remember(project, outcome, target) { moveCommandsFor(project, outcome, target) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.audiotools_sync_title)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                ChoiceHeading(R.string.audiotools_reference)
                candidates.forEach { candidate ->
                    CandidateRow(candidate, selected = candidate.clip.id == referenceId) { referenceId = candidate.clip.id }
                }
                ChoiceHeading(R.string.audiotools_target)
                candidates.forEach { candidate ->
                    CandidateRow(candidate, selected = candidate.clip.id == targetId) { targetId = candidate.clip.id }
                }
                SyncStatus(outcome, locked)
            }
        },
        confirmButton = {
            TextButton(onClick = { onApply(commands) }, enabled = commands.isNotEmpty()) {
                Text(stringResource(R.string.audiotools_move_action))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}

private fun initialPair(candidates: List<AudioCandidate>, selectedIds: Set<String>, primaryId: String?): Pair<String?, String?> {
    val reference = candidates.firstOrNull { it.clip.id == primaryId } ?: candidates.firstOrNull { it.clip.id in selectedIds }
    val target = candidates.firstOrNull { candidate ->
        candidate.clip.id in selectedIds && candidate.clip.id != reference?.clip?.id && candidate.track.id != reference?.track?.id
    }
    return reference?.clip?.id to target?.clip?.id
}

private suspend fun runSync(context: Context, reference: AudioCandidate, target: AudioCandidate): SyncOutcome = try {
    SyncOutcome.Done(analyzeSync(context, reference, target))
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    context.logFailure("Sync analysis failed", error)
    SyncOutcome.Failed
}

private fun isLocked(project: Project, clipId: String): Boolean {
    val group = expandLinked(project, setOf(clipId), linked = true)
    return unlockedClips(project, group).size < group.size
}

private fun moveCommandsFor(project: Project, outcome: SyncOutcome, target: AudioCandidate?): List<Command> {
    val aligned = (outcome as? SyncOutcome.Done)?.result as? SyncResult.Aligned ?: return emptyList()
    val clip = target ?: return emptyList()
    if (aligned.shiftUs == 0L || isLocked(project, clip.clip.id)) return emptyList()
    val group = expandLinked(project, setOf(clip.clip.id), linked = true)
    return moveCommands(project, group, clip.clip.id, aligned.shiftUs, clip.track.id)
}

@Composable
private fun SyncStatus(outcome: SyncOutcome, locked: Boolean) {
    when (outcome) {
        SyncOutcome.Idle -> Text(stringResource(R.string.audiotools_sync_pick))
        SyncOutcome.Analyzing -> AnalyzingRow()
        SyncOutcome.Failed -> Text(stringResource(R.string.audiotools_analysis_failed))
        is SyncOutcome.Done -> SyncResultText(outcome.result)
    }
    if (locked) Text(stringResource(R.string.audiotools_locked_track))
}

@Composable
private fun SyncResultText(result: SyncResult) {
    when (result) {
        is SyncResult.Aligned -> Text(
            stringResource(
                R.string.audiotools_sync_result,
                formatSignedSeconds(result.shiftUs),
                "%d%%".format((result.confidence * PERCENT).roundToInt()),
            ),
        )
        is SyncResult.Refused -> Text(stringResource(result.reason.labelRes()))
    }
}

@Composable
private fun ChoiceHeading(@StringRes label: Int) {
    Text(stringResource(label), style = MaterialTheme.typography.titleSmall)
}

@Composable
private fun CandidateRow(candidate: AudioCandidate, selected: Boolean, onSelect: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = ROW_MIN_HEIGHT)
            .selectable(selected = selected, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(stringResource(R.string.audiotools_sync_candidate, candidate.clip.name.ifBlank { candidate.media.name }, candidate.track.name))
    }
}

private const val PERCENT = 100
private val ROW_MIN_HEIGHT = 48.dp
