package app.framewell.ui.mediapool

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import app.framewell.media.ThumbnailCache
import app.framewell.model.Bin
import app.framewell.model.Media

@Composable
fun MediaCollection(
    media: List<Media>,
    emptyText: String,
    layout: MediaLayout,
    bins: List<Bin>,
    selectedMediaId: String?,
    callbacks: MediaCallbacks,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val thumbnails = remember(context) { ThumbnailCache(context) }
    when {
        media.isEmpty() -> EmptyMedia(emptyText, modifier)
        layout == MediaLayout.Tiles -> MediaGrid(media, bins, selectedMediaId, thumbnails, callbacks, modifier)
        else -> MediaList(media, bins, selectedMediaId, thumbnails, callbacks, modifier)
    }
}

@Composable
private fun EmptyMedia(text: String, modifier: Modifier) {
    Box(modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
        Text(text, style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
private fun MediaGrid(
    media: List<Media>,
    bins: List<Bin>,
    selectedMediaId: String?,
    thumbnails: ThumbnailCache,
    callbacks: MediaCallbacks,
    modifier: Modifier,
) {
    LazyVerticalGrid(
        columns = GridCells.Adaptive(minSize = 160.dp),
        modifier = modifier.fillMaxSize(),
        contentPadding = PaddingValues(12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        items(media, key = { it.id }) { item ->
            MediaTile(item, bins, item.id == selectedMediaId, thumbnails, callbacks)
        }
    }
}

@Composable
private fun MediaList(
    media: List<Media>,
    bins: List<Bin>,
    selectedMediaId: String?,
    thumbnails: ThumbnailCache,
    callbacks: MediaCallbacks,
    modifier: Modifier,
) {
    LazyColumn(
        modifier = modifier.fillMaxSize(),
        contentPadding = PaddingValues(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(media, key = { it.id }) { item ->
            MediaRow(item, bins, item.id == selectedMediaId, thumbnails, callbacks)
        }
    }
}
