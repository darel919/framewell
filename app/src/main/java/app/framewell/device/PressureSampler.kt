package app.framewell.device

import android.content.Context
import android.os.SystemClock
import app.framewell.device.pressure.PressureCore
import app.framewell.device.pressure.PressureHistory
import app.framewell.device.pressure.PressureSensors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

class PressureSampler(context: Context) {
    private val appContext = context.applicationContext
    private val history = PressureHistory(HISTORY_CAPACITY)
    private val mutablePressure = MutableStateFlow(Pressure.Unmeasured)
    private val lock = Any()
    private var holders = 0
    private var job: Job? = null

    val pressure: StateFlow<Pressure> = mutablePressure.asStateFlow()

    fun start(scope: CoroutineScope) {
        synchronized(lock) {
            holders++
            if (job?.isActive != true) job = scope.launch(Dispatchers.Default) { sampleWhileActive() }
        }
    }

    fun stop() {
        synchronized(lock) {
            check(holders > 0) { "stop() called without a matching start()" }
            holders--
            if (holders == 0) {
                job?.cancel()
                job = null
            }
        }
    }

    fun history(): List<PressureSample> = history.snapshot()

    private suspend fun CoroutineScope.sampleWhileActive() {
        val sensors = PressureSensors(appContext)
        while (isActive) {
            sample(sensors)
            delay(SAMPLE_INTERVAL_MS)
        }
    }

    private fun sample(sensors: PressureSensors) {
        val input = sensors.read()
        val pressure = PressureCore.evaluate(input)
        mutablePressure.value = pressure
        history.add(PressureSample(SystemClock.elapsedRealtime(), input, pressure))
    }

    private companion object {
        const val SAMPLE_INTERVAL_MS = 10_000L
        const val HISTORY_CAPACITY = 360
    }
}
