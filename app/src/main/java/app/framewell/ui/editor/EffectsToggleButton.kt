package app.framewell.ui.editor

import androidx.compose.foundation.layout.size
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.IconToggleButton
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.Text
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.ui.viewer.PreviewViewModel

private const val DISABLED_ALPHA = 0.3f
private val EMOJI_SIZE = 22.sp
private val TOUCH_TARGET = 48.dp

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EffectsToggleButton(preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val settings by preview.settings.collectAsStateWithLifecycle()
    val disabled = settings.effectsDisabled
    val label = stringResource(R.string.viewer_disable_effects)
    val glyph = stringResource(R.string.viewer_effects_glyph)
    TooltipBox(
        positionProvider = TooltipDefaults.rememberPlainTooltipPositionProvider(),
        tooltip = { PlainTooltip { Text(label) } },
        state = rememberTooltipState(),
    ) {
        IconToggleButton(
            checked = disabled,
            onCheckedChange = preview::setEffectsDisabled,
            modifier = modifier.size(TOUCH_TARGET),
        ) {
            Text(
                text = glyph,
                fontSize = EMOJI_SIZE,
                modifier = Modifier
                    .alpha(if (disabled) DISABLED_ALPHA else 1f)
                    .clearAndSetSemantics { contentDescription = label },
            )
        }
    }
}
