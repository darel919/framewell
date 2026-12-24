package app.framewell.ui.mediapool

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CloudOff
import androidx.compose.material.icons.filled.PlaylistAdd
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.media.ThumbnailCache
import app.framewell.model.Bin
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.time.formatElapsed

class MediaCallbacks(
    val onSelect: (Media) -> Unit,
    val onAdd: (Media) -> Unit,
    val onRelink: (Media) -> Unit,
    val onMove: (Media, String?) -> Unit,
    val onKeywords: (Media) -> Unit,
    val onRemove: (Media) -> Unit,
)

@Composable
fun MediaTile(
    media: Media,
    bins: List<Bin>,
    selected: Boolean,
    thumbnails: ThumbnailCache,
    callbacks: MediaCallbacks,
    modifier: Modifier = Modifier,
) {
    Card(
        onClick = { callbacks.onSelect(media) },
        modifier = modifier,
        border = selectionBorder(selected),
    ) {
        Column {
            MediaThumbnail(media, thumbnails, Modifier.fillMaxWidth().aspectRatio(16f / 9f))
            Row(
                modifier = Modifier.padding(start = 12.dp, end = 4.dp, top = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                MediaTitle(media, Modifier.weight(1f))
                MediaItemActions(media, bins, callbacks)
            }
            MediaStatus(media, callbacks, Modifier.padding(start = 12.dp, end = 12.dp, bottom = 8.dp))
        }
    }
}

@Composable
fun MediaRow(
    media: Media,
    bins: List<Bin>,
    selected: Boolean,
    thumbnails: ThumbnailCache,
    callbacks: MediaCallbacks,
    modifier: Modifier = Modifier,
) {
    Card(
        onClick = { callbacks.onSelect(media) },
        modifier = modifier.fillMaxWidth(),
        border = selectionBorder(selected),
    ) {
        Row(modifier = Modifier.padding(8.dp), verticalAlignment = Alignment.CenterVertically) {
            MediaThumbnail(media, thumbnails, Modifier.width(112.dp).aspectRatio(16f / 9f))
            Column(Modifier.weight(1f).padding(start = 12.dp)) {
                MediaTitle(media, Modifier)
                MediaStatus(media, callbacks)
            }
            MediaItemActions(media, bins, callbacks)
        }
    }
}

@Composable
private fun selectionBorder(selected: Boolean): BorderStroke? =
    if (selected) BorderStroke(2.dp, MaterialTheme.colorScheme.primary) else null

@Composable
private fun MediaTitle(media: Media, modifier: Modifier) {
    Text(
        text = media.name,
        modifier = modifier,
        style = MaterialTheme.typography.titleSmall,
        maxLines = 2,
        overflow = TextOverflow.Ellipsis,
    )
}

@Composable
private fun MediaStatus(media: Media, callbacks: MediaCallbacks, modifier: Modifier = Modifier) {
    Column(modifier) {
        Text(
            text = mediaSubtitle(media),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (media.offline) OfflineBadge(media, callbacks)
    }
}

@Composable
private fun mediaSubtitle(media: Media): String {
    val kind = stringResource(media.kind.labelRes())
    return if (media.kind == MediaKind.image) kind else stringResource(R.string.media_subtitle, kind, formatElapsed(media.durationUs / 1_000_000L))
}

@Composable
private fun OfflineBadge(media: Media, callbacks: MediaCallbacks) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(
            Icons.Filled.CloudOff,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.error,
            modifier = Modifier.size(18.dp),
        )
        Text(
            stringResource(R.string.media_offline),
            modifier = Modifier.padding(start = 4.dp),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.error,
        )
        TextButton(onClick = { callbacks.onRelink(media) }) {
            Text(stringResource(R.string.media_relink))
        }
    }
}

@Composable
private fun MediaItemActions(media: Media, bins: List<Bin>, callbacks: MediaCallbacks) {
    IconActionButton(
        icon = Icons.Filled.PlaylistAdd,
        name = stringResource(R.string.media_add_name),
        detail = stringResource(R.string.media_add_detail),
        onClick = { callbacks.onAdd(media) },
    )
    MediaItemMenu(media, bins, callbacks)
}
