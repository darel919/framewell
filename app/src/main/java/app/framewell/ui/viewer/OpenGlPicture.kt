package app.framewell.ui.viewer

import android.content.Context
import android.graphics.PixelFormat
import android.graphics.SurfaceTexture
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.TextureView
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.playback.OpenGlPlayback

@Composable
internal fun OpenGlPicture(preview: PreviewViewModel, modifier: Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val hdr by preview.openGl.hdrWindow.collectAsStateWithLifecycle()
    key(hdr) {
        AndroidView(
            modifier = if (playing) modifier.keepScreenOn() else modifier,
            factory = { context ->
                if (hdr) hdrPicture(context, preview.openGl) else sdrPicture(context, preview.openGl)
            },
        )
    }
}

private fun sdrPicture(context: Context, playback: OpenGlPlayback): View =
    TextureView(context).apply {
        surfaceTextureListener = PreviewSurface(playback)
    }

private fun hdrPicture(context: Context, playback: OpenGlPlayback): View =
    SurfaceView(context).apply {
        holder.setFormat(PixelFormat.OPAQUE)
        holder.addCallback(HdrPreviewSurface(playback))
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

private class HdrPreviewSurface(private val playback: OpenGlPlayback) : SurfaceHolder.Callback {
    private var target: Surface? = null

    override fun surfaceCreated(holder: SurfaceHolder) {
        val surface = holder.surface.takeIf { it.isValid } ?: return
        target = surface
        playback.attach(surface)
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) = Unit

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        target?.let { playback.detach(it, null) }
        target = null
    }
}
