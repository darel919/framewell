package app.framewell.ui.media

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
fun MediaScreenBody(
    pool: @Composable () -> Unit,
    monitor: @Composable () -> Unit,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier.fillMaxSize().navigationBarsPadding()) {
        if (maxWidth > maxHeight) {
            Row(Modifier.fillMaxSize()) {
                Pane(Modifier.weight(1f), pool)
                Pane(Modifier.weight(1f).padding(12.dp), monitor)
            }
        } else {
            Column(Modifier.fillMaxSize()) {
                Pane(Modifier.weight(1f), pool)
                Pane(Modifier.weight(1f).padding(12.dp), monitor)
            }
        }
    }
}

@Composable
private fun Pane(modifier: Modifier, content: @Composable () -> Unit) {
    Box(modifier.fillMaxSize()) {
        content()
    }
}
