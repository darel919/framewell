package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.color.autocorrect.AutoColorAnalyzer
import app.framewell.color.autocorrect.AutoColorOutcome
import app.framewell.color.autocorrect.AutoColorWarning
import app.framewell.color.autocorrect.ColorCorrection
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.model.AutoCorrection
import app.framewell.model.Clip
import app.framewell.model.ColourIntent
import app.framewell.model.Media
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.withContext

private const val DEFAULT_STRENGTH = 1f

internal data class AutoColourProposal(
    val sequenceId: String,
    val clipId: String,
    val correction: ColorCorrection,
    val warnings: Set<AutoColorWarning>,
    val partial: Boolean,
)

@Composable
fun AutoColorSection(clip: Clip, media: Media?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val frames = remember(context) { AutoColorFrames(context.applicationContext) }
    var strength by rememberSaveable { mutableStateOf(DEFAULT_STRENGTH) }
    var running by remember { mutableStateOf(false) }
    var proposal by remember { mutableStateOf<AutoColourProposal?>(null) }
    var generation by remember { mutableIntStateOf(0) }
    var analysisJob by remember { mutableStateOf<Job?>(null) }
    val analysisIdentity = listOf(
        clip.id,
        clip.sourceInUs,
        clip.durationUs,
        clip.speed,
        clip.inputOverride,
        clip.sourceProfile,
        clip.preMapping,
        media?.id,
        media?.uri,
        media?.sourceRevision,
        media?.offline,
        media?.colour,
        media?.inputOverride,
        media?.acceptedInput,
    )
    LaunchedEffect(analysisIdentity) {
        generation += 1
        analysisJob?.cancel()
        analysisJob = null
        running = false
        proposal = null
    }
    val basis = remember(clip.id, clip.inputOverride, media?.id, media?.colour, media?.inputOverride, media?.acceptedInput) {
        media?.let { AutoColorAnalyzer.basisOf(it, clip) }
    }
    val support = remember(basis) { AutoColorAnalyzer.support(basis?.signal) }
    InspectorSection(R.string.auto_colour_title) {
        Text(stringResource(R.string.auto_colour_note), style = MaterialTheme.typography.bodySmall)
        basis?.let { Text(basisText(it.master), style = MaterialTheme.typography.bodySmall) }
        if (media != null && !support.analysable) {
            val reason = when {
                support.hdrNotQualified -> R.string.auto_colour_hdr_blocked
                support.reason == "inputNotQualified" -> R.string.auto_colour_input_blocked
                else -> null
            }
            reason?.let { Text(stringResource(it), style = MaterialTheme.typography.bodySmall) }
        }
        ValueSlider(stringResource(R.string.auto_colour_strength), strength, 0f..1f) { strength = it }
        OutlinedButton(
            onClick = {
                media?.let { source ->
                    running = true
                    generation += 1
                    val requestGeneration = generation
                    analysisJob = scope.launchAutoColour(
                        context,
                        editor,
                        frames,
                        editor.state.value.view.sequenceId,
                        clip,
                        source,
                        strength,
                        onProposal = { if (requestGeneration == generation) proposal = it },
                        onFinished = {
                            if (requestGeneration == generation) {
                                running = false
                                analysisJob = null
                            }
                        },
                    )
                }
            },
            enabled = media != null && support.analysable && !running,
        ) {
            Text(stringResource(R.string.auto_colour_action))
        }
        TextButton(
            onClick = { clearAutoCorrection(editor, clip.id) },
            enabled = clip.color.auto != null && !running,
        ) {
            Text(stringResource(R.string.auto_colour_remove))
        }
    }
    val appliedMessage = stringResource(R.string.auto_colour_applied)
    proposal?.let { pending ->
        AutoColorProposalDialog(
            values = pending.correction.describe(context),
            warnings = warningsText(context, pending.warnings, pending.partial),
            onApply = {
                applyAutoCorrection(editor, pending.sequenceId, pending.clipId, pending.correction)
                editor.post(UserMessage.Toast(appliedMessage))
                proposal = null
            },
            onDismiss = { proposal = null },
        )
    }
}

private fun CoroutineScope.launchAutoColour(
    context: Context,
    editor: EditorViewModel,
    frames: AutoColorFrames,
    sequenceId: String,
    clip: Clip,
    media: Media,
    strength: Float,
    onProposal: (AutoColourProposal) -> Unit,
    onFinished: () -> Unit,
): Job = launchReporting(context, editor, R.string.auto_colour_failed) {
    try {
        val sampled = frames.sample(clip, media)
        BackgroundWork.checkpoint(context)
        val outcome = withContext(Dispatchers.Default) {
            AutoColorAnalyzer.analyze(sampled.pixels, AutoColorAnalyzer.basisOf(media, clip).signal)
        }
        when (outcome) {
            AutoColorOutcome.NoFrames ->
                editor.post(blocker(context, R.string.auto_colour_failed, R.string.auto_colour_no_frames))
            AutoColorOutcome.NoSignal ->
                editor.post(blocker(context, R.string.auto_colour_skipped, R.string.auto_colour_no_signal))
            is AutoColorOutcome.Corrected -> onProposal(
                AutoColourProposal(
                    sequenceId = sequenceId,
                    clipId = clip.id,
                    correction = outcome.correction.scaled(strength),
                    warnings = outcome.warnings,
                    partial = sampled.pixels.size < sampled.requested,
                ),
            )
        }
    } finally {
        onFinished()
    }
}

private fun applyAutoCorrection(editor: EditorViewModel, sequenceId: String, clipId: String, correction: ColorCorrection) {
    editor.editClipIn(sequenceId, clipId) { clip ->
        clip.copy(color = clip.color.copy(auto = AutoCorrection(correction.lift, correction.gamma, correction.gain)))
    }
}

private fun clearAutoCorrection(editor: EditorViewModel, clipId: String) {
    editor.editClip(clipId) { clip -> clip.copy(color = clip.color.copy(auto = null)) }
}

@Composable
private fun basisText(master: ColourIntent?): String = stringResource(
    R.string.source_input_fact,
    stringResource(R.string.source_input_title),
    stringResource(basisLabel(master)),
)

@StringRes
private fun basisLabel(master: ColourIntent?): Int = when (master) {
    ColourIntent.pq -> R.string.source_profile_pq
    ColourIntent.hlg -> R.string.source_profile_hlg
    ColourIntent.rec709 -> R.string.source_profile_rec709
    else -> R.string.source_profile_unknown
}

private fun blocker(context: Context, @StringRes title: Int, @StringRes detail: Int): UserMessage.Blocker =
    UserMessage.Blocker(context.getString(title), context.getString(detail))

private fun warningsText(context: Context, warnings: Set<AutoColorWarning>, partial: Boolean): String {
    val parts = mutableListOf<String>()
    if (partial) parts += context.getString(R.string.auto_colour_partial)
    parts += warnings.map { context.getString(warningText(it)) }
    return parts.joinToString(" ")
}

@StringRes
private fun warningText(warning: AutoColorWarning): Int = when (warning) {
    AutoColorWarning.LowLight -> R.string.auto_colour_warning_low_light
    AutoColorWarning.Clipping -> R.string.auto_colour_warning_clipping
}
