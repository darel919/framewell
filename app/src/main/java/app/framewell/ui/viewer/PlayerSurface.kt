package app.framewell.ui.viewer

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.Player
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView

@Composable
fun PlayerSurface(player: Player?, modifier: Modifier = Modifier) {
    AndroidView(
        modifier = modifier,
        factory = { context -> createPlayerView(context) },
        update = { view -> view.player = player },
    )
}

internal fun pictureAspectRatio(width: Int, height: Int): Float =
    width.coerceAtLeast(1).toFloat() / height.coerceAtLeast(1)

private fun createPlayerView(context: Context): PlayerView = PlayerView(context).apply {
    useController = false
    resizeMode = AspectRatioFrameLayout.RESIZE_MODE_FIT
}
