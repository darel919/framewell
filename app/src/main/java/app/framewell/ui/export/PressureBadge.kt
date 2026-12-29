package app.framewell.ui.export

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import app.framewell.device.PressureSampler
import app.framewell.device.PressureSignal
import app.framewell.device.UnavailableSignal
import kotlin.math.roundToInt

@Composable
fun PressureBadge(modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val sampler = remember(context) { PressureSampler(context) }
    DisposableEffect(sampler) {
        sampler.start(scope)
        onDispose { sampler.stop() }
    }
    val pressure by sampler.pressure.collectAsStateWithLifecycle()
    Column(modifier = modifier) {
        Text(
            text = pressureText(pressure),
            style = MaterialTheme.typography.labelLarge,
        )
        pressure.unavailable.forEach { unavailable ->
            Text(
                text = unavailableText(unavailable),
                style = MaterialTheme.typography.labelSmall,
            )
        }
    }
}

@Composable
private fun pressureText(pressure: Pressure): String {
    if (pressure === Pressure.Unmeasured) return stringResource(R.string.pressure_measuring)
    val level = levelText(pressure)
    val minutes = pressure.minutesToFailure ?: return level
    return stringResource(R.string.pressure_minutes, level, minutes.roundToInt())
}

@Composable
private fun levelText(pressure: Pressure): String {
    val level = stringResource(pressure.level.labelRes())
    val reason = pressure.reason ?: return level
    return stringResource(R.string.pressure_cause, level, stringResource(reason.labelRes()))
}

@Composable
private fun unavailableText(unavailable: UnavailableSignal): String = stringResource(
    R.string.pressure_unavailable,
    stringResource(unavailable.signal.labelRes()),
    unavailable.reason,
)

private fun PressureLevel.labelRes(): Int = when (this) {
    PressureLevel.Nominal -> R.string.pressure_nominal
    PressureLevel.Warn -> R.string.pressure_warn
    PressureLevel.Reduce -> R.string.pressure_reduce
    PressureLevel.Pause -> R.string.pressure_pause
}

private fun PressureSignal.labelRes(): Int = when (this) {
    PressureSignal.Thermal -> R.string.pressure_signal_thermal
    PressureSignal.Memory -> R.string.pressure_signal_memory
    PressureSignal.Cpu -> R.string.pressure_signal_cpu
    PressureSignal.Battery -> R.string.pressure_signal_battery
    PressureSignal.Gpu -> R.string.pressure_signal_gpu
    PressureSignal.Npu -> R.string.pressure_signal_npu
}
