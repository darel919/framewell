package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.diagnostics.LogLevel
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.withContext
import java.util.Locale

private const val SUBSYSTEM = "stabilise"

@Composable
fun StabiliseSection(clip: Clip, media: Media?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var running by remember { mutableStateOf(false) }
    var progress by remember { mutableFloatStateOf(0f) }
    val video = media?.takeIf { it.kind == MediaKind.video }
    InspectorSection(R.string.stabilise_title) {
        Text(stringResource(R.string.stabilise_note), style = MaterialTheme.typography.bodySmall)
        if (running) LinearProgressIndicator(progress = { progress }, modifier = Modifier.fillMaxWidth())
        OutlinedButton(
            onClick = {
                video?.let { source ->
                    running = true
                    progress = 0f
                    scope.launchStabilise(context, editor, clip.id, source, { progress = it }) { running = false }
                }
            },
            enabled = video != null && !running,
        ) {
            Text(stringResource(R.string.stabilise_action))
        }
        TextButton(
            onClick = { scope.launchRemoval(context, editor, clip.id) },
            enabled = clip.stabilisation != null && !running,
        ) {
            Text(stringResource(R.string.stabilise_remove))
        }
    }
}

private fun CoroutineScope.launchStabilise(
    context: Context,
    editor: EditorViewModel,
    clipId: String,
    media: Media,
    onProgress: (Float) -> Unit,
    onFinished: () -> Unit,
): Job = launchReporting(context, editor, R.string.stabilise_failed) {
    try {
        stabilise(context, editor, clipId, media, onProgress)
    } finally {
        onFinished()
    }
}

private suspend fun stabilise(
    context: Context,
    editor: EditorViewModel,
    clipId: String,
    media: Media,
    onProgress: (Float) -> Unit,
) {
    val view = editor.state.value.view
    val clip = view.clipById(clipId) ?: return
    BackgroundWork.checkpoint(context)
    val plan = withContext(Dispatchers.Default) { stabilisePlan(clip, media.width, media.height) }
    val frames = decodeStabiliseFrames(context, media, plan, onProgress)
    if (frames == null) {
        editor.post(UserMessage.Blocker(context.getString(R.string.stabilise_failed), context.getString(R.string.stabilise_no_frames)))
        return
    }
    val motionTracks = extractStabiliseMotionTracks(context, media, plan)
    BackgroundWork.checkpoint(context)
    val analysis = withContext(Dispatchers.Default) { stabiliseAnalysis(frames, motionTracks) }
    val report = stabiliseReport(analysis)
    val current = editor.state.value.view.clipById(clipId) ?: return
    val outputAspect = view.width.toFloat() / view.height.coerceAtLeast(1)
    editor.applyAllTo(view.sequenceId, stabiliseCommands(current, analysis, outputAspect))
    logReport(context, report, frames.size)
    val message = if (report.motionSource == "goProGpmf") {
        R.string.stabilise_applied_gopro
    } else {
        R.string.stabilise_applied_visual
    }
    editor.post(
        UserMessage.Toast(
            context.getString(
                message,
                percent(report.meanMotionBefore),
                percent(report.meanMotionAfter),
                factor(report.zoom),
            ),
        ),
    )
}

private fun CoroutineScope.launchRemoval(context: Context, editor: EditorViewModel, clipId: String): Job =
    launchReporting(context, editor, R.string.stabilise_failed) {
        val view = editor.state.value.view
        val clip = view.clipById(clipId) ?: return@launchReporting
        editor.applyAllTo(view.sequenceId, stabiliseRemoveCommands(clip))
        editor.post(UserMessage.Toast(context.getString(R.string.stabilise_removed)))
    }

private fun logReport(context: Context, report: StabiliseReport, frames: Int) {
    val line = String.format(
        Locale.ROOT,
        "motion source %s, visual translation per frame %s%% -> %s%% of frame width, zoom %.3f, %d frames",
        report.motionSource,
        percent(report.meanMotionBefore),
        percent(report.meanMotionAfter),
        report.zoom,
        frames,
    )
    (context.applicationContext as FramewellApp).diagnostics.record(LogLevel.INFO, SUBSYSTEM, line)
}

private fun percent(fraction: Float): String = String.format(Locale.ROOT, "%.3f", fraction * 100)

private fun factor(value: Float): String = String.format(Locale.ROOT, "%.2fx", value)
