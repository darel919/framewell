package app.framewell.ui.viewer

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import app.framewell.model.Media
import java.io.File
import kotlinx.coroutines.delay

private const val POLL_INTERVAL_MS = 100L
private const val MICROS_PER_MILLI = 1_000L

class SourcePlayback(val player: Player) {
    var playing by mutableStateOf(false)
        private set
    var positionUs by mutableLongStateOf(0L)
        private set
    var durationUs by mutableLongStateOf(0L)
        private set

    private val listener = object : Player.Listener {
        override fun onIsPlayingChanged(isPlaying: Boolean) {
            playing = isPlaying
        }

        override fun onPlaybackStateChanged(playbackState: Int) {
            if (playbackState == Player.STATE_READY) syncPosition()
        }
    }

    fun attach() = player.addListener(listener)

    fun detach() = player.removeListener(listener)

    fun load(uri: String?) {
        positionUs = 0L
        durationUs = 0L
        if (uri == null) {
            player.clearMediaItems()
            return
        }
        player.setMediaItem(MediaItem.fromUri(uri))
        player.prepare()
    }

    fun togglePlayback() = if (player.isPlaying) player.pause() else player.play()

    fun seekTo(timeUs: Long) {
        player.seekTo(timeUs / MICROS_PER_MILLI)
        positionUs = timeUs
    }

    fun syncPosition() {
        positionUs = player.currentPosition * MICROS_PER_MILLI
        durationUs = player.duration.takeIf { it > 0L }?.times(MICROS_PER_MILLI) ?: 0L
    }
}

@Composable
fun rememberSourcePlayback(uri: String?): SourcePlayback {
    val context = LocalContext.current
    val player = remember { ExoPlayer.Builder(context).build() }
    val playback = remember(player) { SourcePlayback(player) }
    DisposableEffect(playback) {
        playback.attach()
        onDispose {
            playback.detach()
            player.release()
        }
    }
    LaunchedEffect(uri) { playback.load(uri) }
    LaunchedEffect(playback.playing) {
        while (playback.playing) {
            playback.syncPosition()
            delay(POLL_INTERVAL_MS)
        }
    }
    return playback
}

fun playbackUri(media: Media?): String? = media?.takeUnless { it.offline }?.let { source ->
    source.proxyPath?.let { Uri.fromFile(File(it)).toString() } ?: source.uri
}
