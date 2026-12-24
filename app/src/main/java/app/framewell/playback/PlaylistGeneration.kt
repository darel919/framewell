package app.framewell.playback

import androidx.media3.common.MediaItem

internal fun MediaItem?.belongsTo(generation: Int): Boolean = this?.localConfiguration?.tag == generation
