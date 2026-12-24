package app.framewell.ui.titles

import androidx.annotation.StringRes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.TextStyle
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider

@Composable
fun TextStyleControls(style: TextStyle, onChange: (TextStyle) -> Unit) {
    ValueSlider(stringResource(R.string.text_size_label), style.size, 8f..200f) { v -> onChange(style.copy(size = v)) }
    ValueSlider(stringResource(R.string.text_position_x_label), style.x, -1f..1f) { v -> onChange(style.copy(x = v)) }
    ValueSlider(stringResource(R.string.text_position_y_label), style.y, -1f..1f) { v -> onChange(style.copy(y = v)) }
    SwitchRow(stringResource(R.string.text_bold), style.bold) { v -> onChange(style.copy(bold = v)) }
    Text(stringResource(R.string.text_color_label), style = MaterialTheme.typography.labelLarge)
    ChoiceChips(
        options = TextColor.entries,
        selected = TextColor.of(style.colorArgb),
        labelOf = { stringResource(it.labelRes) },
        onSelect = { color -> onChange(style.copy(colorArgb = color.argb)) },
    )
    Text(stringResource(R.string.text_backdrop_label), style = MaterialTheme.typography.labelLarge)
    ChoiceChips(
        options = Backdrop.entries,
        selected = Backdrop.of(style.backgroundArgb),
        labelOf = { stringResource(it.labelRes) },
        onSelect = { backdrop -> onChange(style.copy(backgroundArgb = backdrop.argb)) },
    )
}

private enum class TextColor(val argb: Long, @StringRes val labelRes: Int) {
    White(0xFFFFFFFF, R.string.text_color_white),
    Yellow(0xFFFFEB3B, R.string.text_color_yellow),
    Cyan(0xFF4DD0E1, R.string.text_color_cyan),
    Black(0xFF000000, R.string.text_color_black);

    companion object {
        fun of(argb: Long): TextColor? = entries.firstOrNull { it.argb == argb }
    }
}

private enum class Backdrop(val argb: Long, @StringRes val labelRes: Int) {
    None(0x00000000, R.string.backdrop_none),
    Dark(0xB3000000, R.string.backdrop_dark);

    companion object {
        fun of(argb: Long): Backdrop = entries.firstOrNull { it.argb == argb } ?: None
    }
}
