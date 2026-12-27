package app.framewell.ui.captions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ml.InferenceRoute
import app.framewell.ml.SkippedRoute
import app.framewell.ml.speech.SpeechPhase
import kotlin.math.roundToInt

private const val LISTED_SKIPS = 3

@Composable
internal fun SpeechCaptionDialog(state: SpeechCaptionState, onRetry: () -> Unit, onDismiss: () -> Unit) {
    when (state) {
        SpeechCaptionState.Idle -> Unit
        is SpeechCaptionState.Running -> RunningDialog(state)
        is SpeechCaptionState.Done -> DoneDialog(state, onDismiss)
        is SpeechCaptionState.Failed -> FailedDialog(state, onRetry, onDismiss)
    }
}

@Composable
private fun RunningDialog(state: SpeechCaptionState.Running) {
    AlertDialog(
        onDismissRequest = {},
        title = { Text(stringResource(R.string.captions_speech_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(runningText(state))
                LinearProgressIndicator(progress = { state.fraction }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {},
    )
}

@Composable
private fun runningText(state: SpeechCaptionState.Running): String = if (state.paused) {
    stringResource(R.string.captions_speech_paused)
} else when (state.phase) {
    SpeechPhase.Downloading -> stringResource(R.string.captions_speech_downloading)
    SpeechPhase.Transcribing -> stringResource(R.string.captions_speech_progress, (state.fraction * 100).roundToInt())
}

@Composable
private fun DoneDialog(state: SpeechCaptionState.Done, onDismiss: () -> Unit) {
    val summary = if (state.added > 0) {
        stringResource(R.string.captions_speech_done, state.added)
    } else {
        stringResource(R.string.captions_speech_none)
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.captions_speech_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(summary)
                if (state.languages.isNotEmpty()) {
                    Text(stringResource(R.string.captions_speech_language, state.languages.joinToString()))
                }
                RouteDetails(state.decoder, state.encoders, state.skipped)
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.captions_speech_close)) }
        },
    )
}

@Composable
private fun FailedDialog(state: SpeechCaptionState.Failed, onRetry: () -> Unit, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.captions_speech_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(R.string.captions_speech_failed, state.message))
                SkippedRoutes(state.skipped)
            }
        },
        confirmButton = {
            TextButton(onClick = onRetry) { Text(stringResource(R.string.captions_speech_retry)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.captions_speech_close)) }
        },
    )
}

@Composable
private fun RouteDetails(decoder: InferenceRoute?, encoders: List<InferenceRoute>, skipped: List<SkippedRoute>) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (decoder != null) Text(stringResource(R.string.captions_speech_route, decoder.label()))
        if (encoders.isNotEmpty()) {
            Text(stringResource(R.string.captions_speech_encoder, encoders.joinToString { it.label() }))
        }
        SkippedRoutes(skipped)
    }
}

@Composable
private fun SkippedRoutes(skipped: List<SkippedRoute>) {
    skipped.take(LISTED_SKIPS).forEach { entry ->
        Text(stringResource(R.string.captions_speech_skipped, entry.route.label(), entry.reason))
    }
}
