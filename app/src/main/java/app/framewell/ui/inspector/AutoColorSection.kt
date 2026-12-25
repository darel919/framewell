package app.framewell.ui.inspector

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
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
import app.framewell.model.Media
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.withContext

private const val DEFAULT_STRENGTH = 1f

@Composable
fun AutoColorSection(clip: Clip, media: Media?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val frames = remember(context) { AutoColorFrames(context.applicationContext) }
    var strength by rememberSaveable { mutableStateOf(DEFAULT_STRENGTH) }
    var running by remember { mutableStateOf(false) }
    InspectorSection(R.string.auto_colour_title) {
        Text(stringResource(R.string.auto_colour_note), style = MaterialTheme.typography.bodySmall)
        ValueSlider(stringResource(R.string.auto_colour_strength), strength, 0f..1f) { strength = it }
        OutlinedButton(
            onClick = {
                media?.let { source ->
                    running = true
                    scope.launchAutoColour(context, editor, frames, editor.state.value.view.sequenceId, clip, source, strength) {
                        running = false
                    }
                }
            },
            enabled = media != null && !running,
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
}

private fun CoroutineScope.launchAutoColour(
    context: Context,
    editor: EditorViewModel,
    frames: AutoColorFrames,
    sequenceId: String,
    clip: Clip,
    media: Media,
    strength: Float,
    onFinished: () -> Unit,
): Job = launchReporting(context, editor, R.string.auto_colour_failed) {
    try {
        val sampled = frames.sample(clip, media)
        val outcome = withContext(Dispatchers.Default) { AutoColorAnalyzer.analyze(sampled.pixels) }
        when (outcome) {
            AutoColorOutcome.NoFrames ->
                editor.post(blocker(context, R.string.auto_colour_failed, R.string.auto_colour_no_frames))
            AutoColorOutcome.NoSignal ->
                editor.post(blocker(context, R.string.auto_colour_skipped, R.string.auto_colour_no_signal))
            is AutoColorOutcome.Corrected -> {
                applyAutoCorrection(editor, sequenceId, clip.id, outcome.correction.scaled(strength))
                val partial = sampled.pixels.size < sampled.requested
                editor.post(UserMessage.Toast(summary(context, outcome.warnings, partial)))
            }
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

private fun blocker(context: Context, @StringRes title: Int, @StringRes detail: Int): UserMessage.Blocker =
    UserMessage.Blocker(context.getString(title), context.getString(detail))

private fun summary(context: Context, warnings: Set<AutoColorWarning>, partial: Boolean): String {
    val parts = mutableListOf(R.string.auto_colour_applied)
    if (partial) parts += R.string.auto_colour_partial
    parts += warnings.map(::warningText)
    return parts.joinToString(" ") { context.getString(it) }
}

@StringRes
private fun warningText(warning: AutoColorWarning): Int = when (warning) {
    AutoColorWarning.LowLight -> R.string.auto_colour_warning_low_light
    AutoColorWarning.Clipping -> R.string.auto_colour_warning_clipping
}
