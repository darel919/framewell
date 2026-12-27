package app.framewell.ui.inspector

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.device.PressureSampler
import app.framewell.device.response.policy.PressureResponse
import app.framewell.diagnostics.LogLevel
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.ml.InferenceRoute
import app.framewell.ml.matting.MattingPhase
import app.framewell.ml.matting.MattingProgress
import app.framewell.ml.matting.MattingResult
import app.framewell.ml.matting.generateMatte
import app.framewell.model.Media
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withContext

private sealed interface MattingDialogState {
    data object Consent : MattingDialogState
    data class Running(val progress: MattingProgress, val paused: Boolean = false) : MattingDialogState
    data class Done(val route: InferenceRoute) : MattingDialogState
    data class Failed(val detail: String) : MattingDialogState
}

@Composable
internal fun MattingDialog(media: Media, clipId: String, sequenceId: String, editor: EditorViewModel, dismiss: () -> Unit) {
    var state by remember { mutableStateOf<MattingDialogState>(MattingDialogState.Consent) }
    var started by remember { mutableStateOf(false) }
    val context = LocalContext.current.applicationContext
    LaunchedEffect(started) {
        if (started) {
            state = runMatting(context, media, { state = it }) { result ->
                editor.applyTo(sequenceId, Command.SetBackgroundMatte(clipId, result.matte)).join()
                val saved = editor.state.value.view.showing(sequenceId)?.clipById(clipId)?.backgroundMatte
                check(saved == result.matte) { context.getString(R.string.matting_clip_changed) }
            }
        }
    }
    AlertDialog(
        onDismissRequest = { if (state !is MattingDialogState.Running) dismiss() },
        title = { Text(stringResource(R.string.matting_title)) },
        text = { MattingDialogContent(state) },
        confirmButton = {
            when (state) {
                MattingDialogState.Consent -> MattingDialogButton(R.string.matting_start) {
                    state = MattingDialogState.Running(MattingProgress(MattingPhase.Download, 0f))
                    started = true
                }
                is MattingDialogState.Running -> Unit
                else -> MattingDialogButton(android.R.string.ok, dismiss)
            }
        },
        dismissButton = {
            if (state is MattingDialogState.Running || state == MattingDialogState.Consent) {
                MattingDialogButton(android.R.string.cancel, dismiss)
            }
        },
    )
}

@Composable
private fun MattingDialogButton(label: Int, action: () -> Unit) {
    TextButton(onClick = action, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(label))
    }
}

@Composable
private fun MattingDialogContent(state: MattingDialogState) {
    when (state) {
        MattingDialogState.Consent -> Text(stringResource(R.string.matting_consent))
        is MattingDialogState.Running -> Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            val label = when {
                state.paused -> R.string.matting_paused
                state.progress.phase == MattingPhase.Download -> R.string.matting_downloading
                else -> R.string.matting_analysing
            }
            Text(stringResource(label))
            LinearProgressIndicator(progress = { state.progress.fraction }, modifier = Modifier.fillMaxWidth())
        }
        is MattingDialogState.Done -> Text(stringResource(R.string.matting_done, state.route.tag))
        is MattingDialogState.Failed -> Text(stringResource(R.string.matting_failed, state.detail))
    }
}

private suspend fun runMatting(
    context: Context,
    media: Media,
    publish: (MattingDialogState.Running) -> Unit,
    save: suspend (MattingResult) -> Unit,
): MattingDialogState = coroutineScope {
    val sampler = PressureSampler(context)
    val diagnostics = (context as FramewellApp).diagnostics
    var progress = MattingProgress(MattingPhase.Download, 0f)
    sampler.start(this)
    try {
        val (result, route) = generateMatte(context, media, checkpoint = {
            ensureActive()
            if (PressureResponse.PauseMlJobs in sampler.activeResponses.value) {
                withContext(Dispatchers.Main) { publish(MattingDialogState.Running(progress, paused = true)) }
                sampler.activeResponses.first { PressureResponse.PauseMlJobs !in it }
                withContext(Dispatchers.Main) { publish(MattingDialogState.Running(progress)) }
            }
        }) { value ->
            withContext(Dispatchers.Main) {
                progress = value
                publish(MattingDialogState.Running(value))
            }
        }
        save(result)
        diagnostics.record(LogLevel.INFO, "matting", "LiteRT ${route.tag}; mean edge change ${result.edgeFlicker ?: "unavailable"}")
        MattingDialogState.Done(route)
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (failure: Exception) {
        diagnostics.record(LogLevel.ERROR, "matting", failure.message.orEmpty())
        MattingDialogState.Failed(failure.message ?: failure.javaClass.simpleName)
    } catch (failure: LinkageError) {
        diagnostics.record(LogLevel.ERROR, "matting", failure.message.orEmpty())
        MattingDialogState.Failed(context.getString(R.string.matting_runtime_unavailable))
    } finally {
        sampler.stop()
    }
}
