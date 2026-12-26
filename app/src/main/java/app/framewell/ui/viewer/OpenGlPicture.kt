package app.framewell.ui.viewer

import android.graphics.SurfaceTexture
import android.view.Surface
import android.view.TextureView
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.playback.OpenGlPlayback

@Composable
internal fun OpenGlPicture(preview: PreviewViewModel, modifier: Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    AndroidView(
        modifier = if (playing) modifier.keepScreenOn() else modifier,
        factory = { context ->
            TextureView(context).apply {
                surfaceTextureListener = PreviewSurface(preview.openGl)
            }
        },
    )
}

private class PreviewSurface(private val playback: OpenGlPlayback) : TextureView.SurfaceTextureListener {
    private lateinit var target: Surface

    override fun onSurfaceTextureAvailable(texture: SurfaceTexture, width: Int, height: Int) {
        target = Surface(texture)
        playback.attach(target)
    }

    override fun onSurfaceTextureSizeChanged(texture: SurfaceTexture, width: Int, height: Int) {
        playback.attach(target)
    }

    override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean {
        playback.detach(target, texture)
        return false
    }

    override fun onSurfaceTextureUpdated(texture: SurfaceTexture) = Unit
}
