package app.framewell.device

import android.content.Context
import android.media.AudioManager
import android.media.AudioRecord
import app.framewell.device.recording.AudioRecorderFactory
import app.framewell.device.recording.AudioRoute
import app.framewell.device.recording.CaptureSession
import app.framewell.device.recording.CaptureTiming
import app.framewell.device.recording.HeadphoneMonitor
import app.framewell.device.recording.LevelMeter
import app.framewell.device.recording.LevelReading
import app.framewell.device.recording.WavWriter
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class VoiceoverRecorder(context: Context) {
    private val appContext = context.applicationContext
    private val route = AudioRoute(appContext.getSystemService(AudioManager::class.java))
    private val recorderFactory = AudioRecorderFactory(appContext)
    private val mutableLevelDb = MutableStateFlow(LevelMeter.SILENCE_DB)
    private val mutableClipping = MutableStateFlow(false)

    @Volatile private var monitoring = false
    @Volatile private var session: CaptureSession? = null
    private var closed = false

    val levelDb: StateFlow<Float> = mutableLevelDb.asStateFlow()
    val clipping: StateFlow<Boolean> = mutableClipping.asStateFlow()

    fun setHeadphoneMonitoring(enabled: Boolean) {
        monitoring = enabled
    }

    @Synchronized
    fun start(file: File) {
        check(!closed)
        requireInternal(file)
        check(session == null) { "A voiceover recording is already running" }
        val recorder = recorderFactory.create()
        val started = runCatching { openSession(file, recorder) }.getOrElse { error ->
            recorder.release()
            throw error
        }
        try {
            started.begin()
            session = started
        } catch (error: Exception) {
            runCatching { started.release() }.exceptionOrNull()?.let(error::addSuppressed)
            throw error
        }
    }

    @Synchronized
    fun stop(): File? {
        val current = session ?: return null
        session = null
        return try {
            current.finish()
        } finally {
            mutableLevelDb.value = LevelMeter.SILENCE_DB
            mutableClipping.value = false
        }
    }

    @Synchronized
    fun close() {
        closed = true
        stop()
    }

    fun timing(): CaptureTiming? = session?.let { runCatching { it.timing() }.getOrNull() }

    fun inputName(): String = route.inputName(session?.routedDevice())

    private fun openSession(file: File, recorder: AudioRecord): CaptureSession {
        val monitor = if (monitoring) HeadphoneMonitor.open() else null
        val writer = runCatching { WavWriter.create(file) }.getOrElse { error ->
            monitor?.release()
            throw error
        }
        return CaptureSession(
            file = file,
            recorder = recorder,
            writer = writer,
            monitor = monitor,
            route = route,
            monitoringEnabled = { monitoring },
            onReading = this::publish,
        )
    }

    private fun publish(reading: LevelReading) {
        mutableLevelDb.value = reading.levelDb
        mutableClipping.value = reading.clipping
    }

    private fun requireInternal(file: File) {
        val path = file.canonicalPath
        val internalRoots = listOf(appContext.filesDir, appContext.cacheDir).map { it.canonicalPath + File.separator }
        require(internalRoots.any { path.startsWith(it) }) { "Voiceover must be written to app internal storage" }
    }
}
