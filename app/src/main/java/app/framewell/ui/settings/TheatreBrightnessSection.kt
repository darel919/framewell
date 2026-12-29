package app.framewell.ui.settings

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R

@Composable
fun TheatreBrightnessSection() {
    val context = LocalContext.current.applicationContext
    val preferences = remember(context) { TheatreBrightnessPreferences(context) }
    var enabled by remember(preferences) { mutableStateOf(preferences.enabled) }
    SettingsSection(R.string.settings_theatre_brightness_title) {
        Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = stringResource(R.string.settings_theatre_brightness_summary),
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier.weight(1f),
            )
            Switch(
                checked = enabled,
                onCheckedChange = {
                    enabled = it
                    preferences.enabled = it
                },
            )
        }
    }
}
