package app.framewell.ui.editor

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.ui.viewer.TipIconButton

private val ItemSize = 48.dp
private val ItemSpacing = 8.dp
private val StripPadding = 4.dp

internal class StripGeometry(
    private val gapPx: Float,
    private val paddingPx: Float,
    private val slotPx: Float,
) {
    fun workspaceAt(x: Float): Workspace? {
        val fromBall = -x - gapPx - paddingPx
        if (fromBall < 0f) return null
        val slot = (fromBall / slotPx).toInt()
        return Workspace.entries.getOrNull(Workspace.entries.lastIndex - slot)
    }
}

@Composable
internal fun rememberStripGeometry(): StripGeometry {
    val density = LocalDensity.current
    return remember(density) {
        with(density) {
            StripGeometry(
                gapPx = MenuGap.toPx(),
                paddingPx = StripPadding.toPx(),
                slotPx = (ItemSize + ItemSpacing).toPx(),
            )
        }
    }
}

@Composable
internal fun WorkspaceStrip(
    highlighted: Workspace?,
    onSelect: (Workspace) -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(percent = 50),
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
        shadowElevation = 4.dp,
    ) {
        Row(
            modifier = Modifier.padding(StripPadding),
            horizontalArrangement = Arrangement.spacedBy(ItemSpacing),
        ) {
            Workspace.entries.forEach { workspace ->
                TipIconButton(
                    icon = workspace.icon,
                    label = stringResource(workspace.labelRes),
                    onClick = { onSelect(workspace) },
                    selected = workspace == highlighted,
                )
            }
        }
    }
}
