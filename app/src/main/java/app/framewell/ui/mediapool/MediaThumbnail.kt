package app.framewell.ui.mediapool

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material.icons.filled.Image as ImageIcon
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import app.framewell.R
import app.framewell.media.ThumbnailCache
import app.framewell.model.Media
import app.framewell.model.MediaKind

@Composable
fun MediaThumbnail(media: Media, thumbnails: ThumbnailCache, modifier: Modifier = Modifier) {
    val bitmap by produceState<ImageBitmap?>(initialValue = null, media.id, thumbnails) {
        value = if (media.kind == MediaKind.audio) null else thumbnails.thumbnail(media, 0L)?.asImageBitmap()
    }
    Box(
        modifier = modifier.background(MaterialTheme.colorScheme.surfaceVariant),
        contentAlignment = Alignment.Center,
    ) {
        val image = bitmap
        if (image != null) {
            Image(image, contentDescription = null, modifier = Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        } else {
            Icon(media.kind.icon(), contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

fun MediaKind.icon(): ImageVector = when (this) {
    MediaKind.video -> Icons.Filled.Movie
    MediaKind.audio -> Icons.Filled.MusicNote
    MediaKind.image -> Icons.Filled.ImageIcon
}

@StringRes
fun MediaKind.labelRes(): Int = when (this) {
    MediaKind.video -> R.string.kind_video
    MediaKind.audio -> R.string.kind_audio
    MediaKind.image -> R.string.kind_image
}
