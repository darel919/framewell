package app.framewell.ui.mix

import android.content.Context
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.NativeCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.feedback.launchReporting
import app.framewell.ui.inspector.editClip
import app.framewell.ui.viewer.decodeAudioWindow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val MICROS_PER_SECOND = 1_000_000L
private const val LOUDNESS_SAMPLE_RATE = 48_000
private const val MAX_LOUDNESS_SECONDS = 300L
private const val NORMALIZE_TARGET_LUFS = -14f

@Composable
fun LoudnessRow(clip: Clip, media: Media?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var measuring by remember { mutableStateOf(false) }
    var lufs by remember(clip.id, clip.sourceInUs, clip.durationUs) { mutableStateOf<Float?>(null) }
    Row {
        TextButton(
            onClick = {
                val source = media ?: return@TextButton
                measuring = true
                scope.launchReporting(context, editor, R.string.mix_loudness_failed) {
                    try {
                        lufs = measureLoudness(context, source, clip)
                    } finally {
                        measuring = false
                    }
                }
            },
            enabled = media != null && !measuring,
        ) {
            Text(stringResource(R.string.mix_measure_loudness))
        }
        Spacer(Modifier.width(8.dp))
        lufs?.let { value ->
            Text(
                text = if (value.isFinite()) stringResource(R.string.mix_lufs_value, value) else stringResource(R.string.mix_lufs_none),
            )
            NormalizeButton(clip, measuredLufs = value, editor = editor)
        }
    }
}

@Composable
private fun NormalizeButton(clip: Clip, measuredLufs: Float, editor: EditorViewModel) {
    val gainDb = NORMALIZE_TARGET_LUFS - measuredLufs
    Spacer(Modifier.width(8.dp))
    TextButton(
        onClick = { editor.editClip(clip.id) { it.copy(gainDb = gainDb) } },
        enabled = gainDb in CLIP_GAIN_RANGE,
    ) {
        Text(stringResource(R.string.mix_normalize_loudness))
    }
}

private suspend fun measureLoudness(context: Context, media: Media, clip: Clip): Float {
    val spanUs = minOf((clip.durationUs * clip.speed).toLong(), MAX_LOUDNESS_SECONDS * MICROS_PER_SECOND)
    val stereo = decodeAudioWindow(
        context = context,
        media = media,
        startUs = clip.sourceInUs,
        endUs = clip.sourceInUs + spanUs,
        sampleRate = LOUDNESS_SAMPLE_RATE,
        mono = false,
    )
    return withContext(Dispatchers.Default) { NativeCore.integratedLufs(stereo, LOUDNESS_SAMPLE_RATE) }
}
