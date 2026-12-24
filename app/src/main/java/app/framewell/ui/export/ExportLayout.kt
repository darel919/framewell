package app.framewell.ui.export

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
internal fun ExportLayout(
    preview: @Composable (Modifier) -> Unit,
    status: @Composable () -> Unit,
    settings: @Composable (Modifier) -> Unit,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier.navigationBarsPadding().padding(16.dp)) {
        if (maxWidth > maxHeight) {
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    preview(Modifier.weight(1f))
                    status()
                }
                settings(Modifier.weight(1f).fillMaxHeight())
            }
        } else {
            Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                preview(Modifier.weight(PORTRAIT_PREVIEW_WEIGHT))
                status()
                settings(Modifier.weight(1f - PORTRAIT_PREVIEW_WEIGHT))
            }
        }
    }
}

private const val PORTRAIT_PREVIEW_WEIGHT = 0.4f
