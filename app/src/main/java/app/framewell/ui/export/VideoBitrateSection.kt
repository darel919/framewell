package app.framewell.ui.export

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import app.framewell.R
import kotlin.math.roundToInt

@Composable
internal fun VideoBitrateSection(
    bitrate: Int,
    range: IntRange,
    durationUs: Long,
    audioOnly: Boolean,
    onBitrate: (Int) -> Unit,
) {
    val value = stringResource(R.string.export_bitrate_value, bitrate.toFloat() / BITS_PER_MEGABIT)
    val readout = stringResource(R.string.slider_readout, stringResource(R.string.export_bitrate_title), value)
    val megabytes = estimatedMegabytes(bitrate, durationUs, audioOnly)
    Column {
        Text(readout, style = MaterialTheme.typography.bodyMedium)
        Slider(
            value = bitrate.toFloat(),
            onValueChange = { onBitrate(snapToStep(it)) },
            valueRange = range.first.toFloat()..range.last.toFloat(),
            enabled = !audioOnly,
            modifier = Modifier.semantics { contentDescription = readout },
        )
        Text(stringResource(R.string.export_estimated_size, megabytes), style = MaterialTheme.typography.bodySmall)
    }
}

private fun snapToStep(bitrate: Float): Int = (bitrate / BITRATE_STEP).roundToInt() * BITRATE_STEP

private fun estimatedMegabytes(bitrate: Int, durationUs: Long, audioOnly: Boolean): Long {
    val videoBitsPerSecond = if (audioOnly) 0L else bitrate.toLong()
    val bits = (videoBitsPerSecond + AUDIO_BITS_PER_SECOND) * durationUs / MICROS_PER_SECOND
    return bits / BITS_PER_BYTE / BYTES_PER_MEGABYTE
}

private const val BITS_PER_MEGABIT = 1_000_000f
private const val BITRATE_STEP = 100_000
private const val AUDIO_BITS_PER_SECOND = 128_000L
private const val MICROS_PER_SECOND = 1_000_000L
private const val BITS_PER_BYTE = 8L
private const val BYTES_PER_MEGABYTE = 1_000_000L
