package app.framewell.ui.viewer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import android.graphics.PixelFormat
import android.view.SurfaceHolder
import android.view.SurfaceView
import app.framewell.R

@Composable
fun SoftwarePicture(preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val description = stringResource(R.string.viewer_software_picture)
    AndroidView(
        modifier = modifier.fillMaxSize().background(Color.Black).semantics {
            contentDescription = description
        },
        factory = { context ->
            SurfaceView(context).apply {
                isFocusable = false
                holder.setFormat(PixelFormat.OPAQUE)
                holder.addCallback(object : SurfaceHolder.Callback {
                    override fun surfaceCreated(holder: SurfaceHolder) = Unit

                    override fun surfaceChanged(
                        holder: SurfaceHolder,
                        format: Int,
                        width: Int,
                        height: Int,
                    ) {
                        preview.attachSoftwareSurface(holder.surface, width, height)
                    }

                    override fun surfaceDestroyed(holder: SurfaceHolder) {
                        preview.detachSoftwareSurface(holder.surface)
                    }
                })
            }
        },
    )
}

@Composable
internal fun PreviewPicture(preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val player by preview.activePlayer.collectAsStateWithLifecycle()
    val openGl by preview.openGl.active.collectAsStateWithLifecycle()
    when {
        software -> SoftwarePicture(preview, modifier)
        openGl -> OpenGlPicture(preview, modifier)
        else -> PlayerSurface(player, modifier)
    }
}
