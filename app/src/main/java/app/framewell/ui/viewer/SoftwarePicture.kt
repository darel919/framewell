package app.framewell.ui.viewer

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.playback.SoftwareFrame

@Composable
fun SoftwarePicture(frame: SoftwareFrame?, modifier: Modifier = Modifier) {
    val bitmap = frame?.bitmap?.asImageBitmap() ?: return
    Image(
        bitmap = bitmap,
        contentDescription = stringResource(R.string.viewer_software_picture),
        modifier = modifier.background(Color.Black).fillMaxSize(),
    )
}
