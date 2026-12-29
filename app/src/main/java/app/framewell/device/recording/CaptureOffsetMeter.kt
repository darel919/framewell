package app.framewell.device.recording

import android.content.Context
import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow

internal class CaptureOffsetMeter(context: Context) : AutoCloseable {
    private val audio = context.getSystemService(AudioManager::class.java)
    private val capture = LoopbackCapture(context)
    private val result = MutableStateFlow<Long?>(null)
    private var calibration: LoopbackReading? = null
    private var route = snapshot()
    private var changes = 0L
    private val devices = object : AudioDeviceCallback() {
        override fun onAudioDevicesAdded(addedDevices: Array<out AudioDeviceInfo>) = refresh()
        override fun onAudioDevicesRemoved(removedDevices: Array<out AudioDeviceInfo>) = refresh()
    }
    private val communication = AudioManager.OnCommunicationDeviceChangedListener { refresh() }

    val offsetUs = result.asStateFlow()

    init {
        audio.registerAudioDeviceCallback(devices, Handler(Looper.getMainLooper()))
        audio.addOnCommunicationDeviceChangedListener(context.mainExecutor, communication)
    }

    suspend fun measure(): Boolean {
        val initial = synchronized(this) {
            refresh()
            changes
        }
        val reading = capture.measure()
        return accept(initial, reading)
    }

    @Synchronized
    private fun accept(initial: Long, reading: LoopbackReading?): Boolean {
        refresh()
        if (initial != changes || reading == null || !route.includesOutput(reading.outputId)) return false
        calibration = reading
        result.value = reading.offsetUs
        return true
    }

    @Synchronized
    fun startRoute(): Long {
        refresh()
        return changes
    }

    @Synchronized
    fun checkedOffset(startRoute: Long, inputId: Int?): Long? {
        refresh()
        if (startRoute != changes) return null
        val current = calibration ?: return null
        if (inputId != current.inputId) invalidate()
        return result.value
    }

    @Synchronized
    fun refresh() {
        val current = snapshot()
        if (current != route) {
            route = current
            invalidate()
        }
    }

    private fun invalidate() {
        changes++
        calibration = null
        result.value = null
    }

    override fun close() {
        audio.unregisterAudioDeviceCallback(devices)
        audio.removeOnCommunicationDeviceChangedListener(communication)
    }

    private fun snapshot(): RouteSnapshot {
        val outputs = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            audio.getAudioDevicesForAttributes(loopbackOutputAttributes).map { it.id }.toSet()
        } else {
            null
        }
        val devices = audio.getDevices(AudioManager.GET_DEVICES_INPUTS) + audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS)
        val available = devices.map { it.id }.toSet()
        return RouteSnapshot(available, outputs, audio.communicationDevice?.id)
    }

    private data class RouteSnapshot(val available: Set<Int>, val outputs: Set<Int>?, val communication: Int?) {
        fun includesOutput(id: Int): Boolean = (outputs ?: available).contains(id)
    }
}
