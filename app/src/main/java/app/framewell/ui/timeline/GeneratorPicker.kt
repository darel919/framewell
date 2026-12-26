package app.framewell.ui.timeline

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Generator
import app.framewell.model.GeneratorPattern

internal data class GeneratorChoice(val generator: Generator, @StringRes val label: Int)

internal val GENERATOR_CHOICES = listOf(
    GeneratorChoice(Generator(GeneratorPattern.colorBars75), R.string.generator_color_bars_75),
    GeneratorChoice(Generator(GeneratorPattern.colorBars100), R.string.generator_color_bars_100),
    GeneratorChoice(Generator(GeneratorPattern.grayRamp), R.string.generator_gray_ramp),
    GeneratorChoice(Generator(GeneratorPattern.pluge), R.string.generator_pluge),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFFFFFFFF), R.string.generator_solid_white),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFF808080), R.string.generator_solid_grey),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFF000000), R.string.generator_solid_black),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFFFF0000), R.string.generator_solid_red),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFF00FF00), R.string.generator_solid_green),
    GeneratorChoice(Generator(GeneratorPattern.solid, 0xFF0000FF), R.string.generator_solid_blue),
)

@Composable
internal fun GeneratorPickerDialog(onPick: (GeneratorChoice) -> Unit, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.generator_insert)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                GENERATOR_CHOICES.forEach { choice ->
                    TextButton(onClick = { onPick(choice) }, modifier = Modifier.fillMaxWidth()) {
                        Text(stringResource(choice.label))
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) } },
    )
}
