package app.framewell.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.device.DeviceBenchmark
import app.framewell.device.DeviceProfile
import app.framewell.editor.EditorViewModel
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun BenchmarkSection(editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val benchmark = remember(context) { DeviceBenchmark(context.applicationContext) }
    var profile by remember { mutableStateOf<DeviceProfile?>(null) }
    var running by remember { mutableStateOf(false) }
    LaunchedEffect(benchmark) { profile = withContext(Dispatchers.IO) { benchmark.profile() } }
    SettingsSection(R.string.benchmark_title) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            BenchmarkSpeedMetrics(profile)
            BenchmarkCapabilityMetrics(profile)
        }
        OutlinedButton(
            onClick = {
                scope.launchReporting(context, editor, R.string.benchmark_failed) {
                    running = true
                    try {
                        profile = benchmark.run(force = true)
                    } finally {
                        running = false
                    }
                }
            },
            enabled = !running,
        ) {
            Text(stringResource(if (running) R.string.benchmark_measuring else R.string.benchmark_rerun))
        }
    }
}

@Composable
private fun BenchmarkSpeedMetrics(profile: DeviceProfile?) {
    val notMeasured = stringResource(R.string.benchmark_not_measured)
    MetricRow(
        stringResource(R.string.benchmark_h264_encode),
        profile?.h264EncodeFps?.let { stringResource(R.string.benchmark_fps, it) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_h264_decode),
        profile?.h264DecodeFps?.let { stringResource(R.string.benchmark_fps, it) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_fill_rate),
        profile?.fillRateMpxPerSec?.let { stringResource(R.string.benchmark_mpx, it) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_storage_speed),
        profile?.let { stringResource(R.string.benchmark_mb_per_sec, it.storageMbPerSec) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_recording_latency),
        profile?.let { stringResource(R.string.benchmark_ms, it.recordingLatencyUs / MICROS_PER_MILLI) } ?: notMeasured,
    )
}

@Composable
private fun BenchmarkCapabilityMetrics(profile: DeviceProfile?) {
    val notMeasured = stringResource(R.string.benchmark_not_measured)
    MetricRow(
        stringResource(R.string.benchmark_preview_height),
        profile?.let { stringResource(R.string.benchmark_px, it.maxPreviewHeight) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_video_tracks),
        profile?.let { stringResource(R.string.benchmark_count, it.maxVideoTracks) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_codec_instances),
        profile?.let { stringResource(R.string.benchmark_count, it.maxCodecInstances) } ?: notMeasured,
    )
    MetricRow(
        stringResource(R.string.benchmark_4k),
        profile?.let { stringResource(if (it.supports4k) R.string.benchmark_yes else R.string.benchmark_no) } ?: notMeasured,
    )
}

private const val MICROS_PER_MILLI = 1000.0
