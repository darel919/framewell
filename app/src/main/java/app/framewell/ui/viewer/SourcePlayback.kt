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
import androidx.media3.exoplayer.SeekParameters
import app.framewell.engine.askCore
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.render.timeline.modelJson
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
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
    private var rangeEndUs: Long? = null

    private val listener = object : Player.Listener {
        override fun onIsPlayingChanged(isPlaying: Boolean) {
            playing = isPlaying
            if (!isPlaying && player.playbackState == Player.STATE_READY && rangeEndUs == null) syncPosition()
        }

        override fun onPlaybackStateChanged(playbackState: Int) {
            if (playbackState == Player.STATE_READY) syncDuration()
        }
    }

    fun attach() = player.addListener(listener)

    fun detach() = player.removeListener(listener)

    fun load(uri: String?) {
        rangeEndUs = null
        positionUs = 0L
        durationUs = 0L
        if (uri == null) {
            player.clearMediaItems()
            return
        }
        player.setMediaItem(MediaItem.fromUri(uri))
        player.prepare()
    }

    fun togglePlayback() {
        rangeEndUs = null
        if (player.isPlaying) player.pause() else player.play()
    }

    fun playRange(inUs: Long, outUs: Long) {
        seekTo(inUs)
        rangeEndUs = outUs
        player.play()
    }

    fun stepFrame(direction: Int, frameUs: Long) {
        if (player.isPlaying) syncPosition()
        player.pause()
        val frame = (positionUs + MICROS_PER_MILLI) / frameUs
        seekTo(clampToDuration((frame + direction) * frameUs))
    }

    fun seekTo(timeUs: Long) {
        rangeEndUs = null
        player.seekTo((timeUs + MICROS_PER_MILLI - 1) / MICROS_PER_MILLI)
        positionUs = timeUs
    }

    fun syncPosition() {
        positionUs = player.currentPosition * MICROS_PER_MILLI
        syncDuration()
        val end = rangeEndUs ?: return
        if (positionUs >= end) stopAt(end)
    }

    private fun syncDuration() {
        durationUs = player.duration.takeIf { it > 0L }?.times(MICROS_PER_MILLI) ?: 0L
    }

    private fun stopAt(timeUs: Long) {
        player.pause()
        seekTo(timeUs)
    }

    private fun clampToDuration(timeUs: Long): Long {
        val floored = timeUs.coerceAtLeast(0L)
        return if (durationUs > 0L) floored.coerceAtMost(durationUs) else floored
    }
}

@Composable
fun rememberSourcePlayback(uri: String?): SourcePlayback {
    val context = LocalContext.current
    val player = remember {
        ExoPlayer.Builder(context).setSeekParameters(SeekParameters.EXACT).build()
    }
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

fun media3SourceTrackAvailable(media: Media): Boolean = askCore("render", "media3SourceTrackAvailable") {
    put("media", modelJson(Media.serializer(), media))
}.jsonPrimitive.boolean

fun playbackUri(media: Media?, trackAvailable: Boolean): String? = media
    ?.takeUnless { it.offline || (it.kind == MediaKind.video && !trackAvailable) }
    ?.let { source ->
    source.proxyPath?.let { Uri.fromFile(File(it)).toString() } ?: source.uri
}
