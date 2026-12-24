package app.framewell.ui.editor

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.StarOutline
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconToggleButton
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.Text
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.ui.viewer.PreviewViewModel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EffectsToggleButton(preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val settings by preview.settings.collectAsStateWithLifecycle()
    val disabled = settings.effectsDisabled
    val label = stringResource(R.string.viewer_disable_effects)
    TooltipBox(
        positionProvider = TooltipDefaults.rememberPlainTooltipPositionProvider(),
        tooltip = { PlainTooltip { Text(label) } },
        state = rememberTooltipState(),
    ) {
        IconToggleButton(
            checked = disabled,
            onCheckedChange = preview::setEffectsDisabled,
            modifier = modifier,
        ) {
            if (disabled) {
                Icon(Icons.Outlined.StarOutline, contentDescription = label)
            } else {
                Icon(EffectsStarIcon, contentDescription = label, tint = Color.Unspecified)
            }
        }
    }
}
