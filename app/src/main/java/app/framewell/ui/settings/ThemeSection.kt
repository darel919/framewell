package app.framewell.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.theme.ThemeMode
import app.framewell.ui.theme.ThemeViewModel

@Composable
fun ThemeSection() {
    val theme = viewModel<ThemeViewModel>()
    SettingsSection(R.string.theme_title) {
        ChoiceChips(
            options = ThemeMode.entries,
            selected = theme.mode,
            labelOf = { stringResource(it.labelRes) },
            onSelect = { theme.select(it) },
        )
    }
}
