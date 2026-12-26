package app.framewell.ui.editor

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.device.Reading
import app.framewell.device.pressure.CpuLoadMeter
import app.framewell.device.pressure.GpuFrameShare
import app.framewell.render.visual.GpuFrameTimer
import kotlinx.coroutines.delay
import kotlin.math.roundToInt

private const val SAMPLE_INTERVAL_MS = 1_000L
private const val PERCENT = 100f
private const val NO_SHARE_REASON = "GPU share needs a positive timeline frame rate"

private class DeviceLoad(val cpuShare: Float, val gpu: Reading<Int>?)

@Composable
fun DeviceLoadReadout(timelineFps: Float, modifier: Modifier = Modifier) {
    val load by rememberDeviceLoad(timelineFps)
    val current = load
    val pending = stringResource(R.string.editor_load_pending)
    val cpuText = current?.let { percentText(it.cpuShare) } ?: pending
    val gpuText = when (val gpu = current?.gpu) {
        null -> pending
        is Reading.Available -> "${gpu.value}%"
        is Reading.Unavailable -> stringResource(R.string.editor_load_unavailable)
    }
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        LoadText(stringResource(R.string.editor_cpu_share, cpuText))
        LoadText(stringResource(R.string.editor_gpu_share, gpuText))
    }
}

@Composable
private fun rememberDeviceLoad(timelineFps: Float): State<DeviceLoad?> =
    produceState<DeviceLoad?>(null, timelineFps) {
        val cpu = CpuLoadMeter()
        while (true) {
            delay(SAMPLE_INTERVAL_MS)
            value = DeviceLoad(cpuShare = cpu.sample(), gpu = gpuReading(timelineFps, GpuFrameTimer.latest()))
        }
    }

private fun gpuReading(timelineFps: Float, sample: Reading<Long>?): Reading<Int>? = when (sample) {
    null -> null
    is Reading.Unavailable -> sample
    is Reading.Available -> GpuFrameShare.read(timelineFps, sample.value)?.let { Reading.Available(it) }
        ?: Reading.Unavailable(NO_SHARE_REASON)
}

@Composable
private fun LoadText(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}

private fun percentText(share: Float): String = "${(share * PERCENT).roundToInt()}%"
