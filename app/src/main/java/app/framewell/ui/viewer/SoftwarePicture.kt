package app.framewell.ui.viewer

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.playback.SoftwareFrame

@Composable
fun SoftwarePicture(frame: SoftwareFrame?, modifier: Modifier = Modifier) {
    val bitmap = frame?.bitmap?.asImageBitmap()
    if (bitmap == null) {
        Box(modifier.background(Color.Black))
        return
    }
    Image(
        bitmap = bitmap,
        contentDescription = stringResource(R.string.viewer_software_picture),
        modifier = modifier.background(Color.Black).fillMaxSize(),
    )
}

@Composable
internal fun PreviewPicture(preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val frame by preview.softwareFrame.collectAsStateWithLifecycle()
    val player by preview.activePlayer.collectAsStateWithLifecycle()
    val openGl by preview.openGl.active.collectAsStateWithLifecycle()
    when {
        software -> SoftwarePicture(frame, modifier)
        openGl -> OpenGlPicture(preview, modifier)
        else -> PlayerSurface(player, modifier)
    }
}
