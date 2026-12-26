package app.framewell.playback

import android.content.Context
import android.util.Log
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Project
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch

internal class NativeAudio(
    private val context: Context,
    private val scope: CoroutineScope,
    private val playing: MutableStateFlow<Boolean>,
    private val onStopped: () -> Unit,
    private val onFailure: (Throwable) -> Unit,
) {
    private val worker = Executors.newSingleThreadExecutor()
    private val focus = AudioFocus(context, ::onFocusChange)
    private val lock = Any()
    private val pendingSeeks = AtomicInteger()
    private var handle = 0L
    private var files: AudioFiles? = null
    private var loaded: Project? = null
    private var volume = 1f
    private var lastUs = 0L

    @Volatile
    private var started = false

    @Volatile
    private var wanted = false

    var active = false
        private set

    var ended = false
        private set

    fun load(project: Project, positionUs: Long, resume: Boolean) {
        if (active && loaded == project) return
        closeTransport()
        active = true
        loaded = project
        lastUs = positionUs
        ended = false
        Log.i(TAG, "Audio transport load at ${positionUs}us")
        val origin = AudioFiles(context)
        val volumeAtLoad = volume
        worker.execute {
            try {
                val json = CoreJson.format.encodeToString(Project.serializer(), project)
                val opened = NativeCore.openAudioTransport(json, origin)
                NativeCore.volumeAudioTransport(opened, volumeAtLoad)
                NativeCore.seekAudioTransport(opened, positionUs)
                synchronized(lock) {
                    handle = opened
                    files = origin
                }
            } catch (error: Exception) {
                origin.close()
                fail(error)
            }
        }
        if (resume) play()
    }

    fun play(): Boolean {
        if (!active || !focus.acquire()) return false
        ended = false
        wanted = true
        playing.value = true
        worker.execute {
            withTransport {
                NativeCore.playAudioTransport(it)
                started = wanted
            }
        }
        return true
    }

    fun pause() {
        if (!active) return
        positionUs()
        wanted = false
        started = false
        playing.value = false
        focus.release()
        worker.execute { withTransport { NativeCore.pauseAudioTransport(it) } }
    }

    fun seekTo(positionUs: Long) {
        if (!active) return
        lastUs = positionUs
        ended = false
        pendingSeeks.incrementAndGet()
        worker.execute {
            try {
                withTransport { NativeCore.seekAudioTransport(it, positionUs) }
            } finally {
                pendingSeeks.decrementAndGet()
            }
        }
    }

    fun setVolume(next: Float) {
        volume = next
        worker.execute { withTransport { NativeCore.volumeAudioTransport(it, next) } }
    }

    fun positionUs(): Long {
        if (!started || pendingSeeks.get() > 0) return lastUs
        val reading = synchronized(lock) {
            if (handle == 0L) null else NativeCore.statusAudioTransport(handle) to handle
        } ?: return lastUs
        lastUs = reading.first[POSITION]
        when (reading.first[STATE]) {
            STATE_PLAYING -> Unit
            STATE_FAILED -> stopWithFailure(reading.second)
            STATE_ENDED -> stopByEngine(ended = true)
            else -> stopByEngine(ended = false)
        }
        return lastUs
    }

    fun clear() {
        if (!active) return
        wanted = false
        started = false
        active = false
        loaded = null
        focus.release()
        closeTransport()
    }

    fun release() {
        clear()
        worker.shutdown()
    }

    private fun stopByEngine(ended: Boolean) {
        wanted = false
        started = false
        this.ended = ended
        playing.value = false
        focus.release()
        onStopped()
    }

    private fun stopWithFailure(transport: Long) {
        val message = NativeCore.errorAudioTransport(transport)
        wanted = false
        started = false
        playing.value = false
        focus.release()
        onFailure(CoreException(message))
    }

    private fun onFocusChange(change: Int) {
        if (!active || !pausesOnFocusChange(change)) return
        pause()
        onStopped()
    }

    private fun closeTransport() {
        worker.execute {
            val (closing, opened) = synchronized(lock) {
                (handle to files).also {
                    handle = 0L
                    files = null
                }
            }
            if (closing != 0L) NativeCore.closeAudioTransport(closing)
            opened?.close()
        }
    }

    private fun withTransport(command: (Long) -> Unit) {
        try {
            val transport = synchronized(lock) { handle }
            if (transport != 0L) command(transport)
        } catch (error: CoreException) {
            fail(error)
        }
    }

    private fun fail(error: Throwable) {
        scope.launch {
            wanted = false
            started = false
            playing.value = false
            focus.release()
            onFailure(error)
        }
    }

    private companion object {
        const val TAG = "NativeAudio"
        const val STATE = 0
        const val POSITION = 1
        const val STATE_PLAYING = 1L
        const val STATE_FAILED = 2L
        const val STATE_ENDED = 3L
    }
}
