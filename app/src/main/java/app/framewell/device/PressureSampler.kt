package app.framewell.device

import android.content.Context
import android.os.SystemClock
import app.framewell.device.pressure.PressureCore
import app.framewell.device.pressure.PressureHistory
import app.framewell.device.pressure.PressureSensors
import app.framewell.device.pressure.TimeToFailureConfidence
import app.framewell.device.response.history.PressureHistoryRecord
import app.framewell.device.response.policy.PressureResponse
import app.framewell.device.response.policy.PressureResponseTracker
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class PressureSampler(context: Context) {
    private val appContext = context.applicationContext
    private val history = PressureHistory<PressureSample>(HISTORY_CAPACITY)
    private val responseTracker = PressureResponseTracker(HISTORY_CAPACITY)
    private val mutablePressure = MutableStateFlow(Pressure.Unmeasured)
    private val lock = Any()
    private var holders = 0
    private var job: Job? = null
    @Volatile private var timelineFps: Float? = null

    val pressure: StateFlow<Pressure> = mutablePressure.asStateFlow()
    internal val work = responseTracker.work
    internal val activeResponses: StateFlow<Set<PressureResponse>> = responseTracker.active

    fun setTimelineFrameRate(fps: Float?) {
        timelineFps = fps
    }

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

    internal fun pressureHistory(): List<PressureHistoryRecord> = responseTracker.history()

    internal fun exportPressureHistory(): String = responseTracker.exportHistory()

    private suspend fun CoroutineScope.sampleWhileActive() {
        val sensors = PressureSensors(appContext)
        while (isActive) {
            sample(sensors)
            delay(SAMPLE_INTERVAL_MS)
        }
    }

    private fun sample(sensors: PressureSensors) {
        val snapshot = sensors.read(timelineFps)
        val estimates = history.snapshot().takeLast(CONFIDENCE_WINDOW).map { it.pressure.minutesToFailure }
        val core = PressureCore.evaluate(snapshot)
        val pressure = core.copy(
            timeToFailureConfidence = TimeToFailureConfidence.of(estimates + core.minutesToFailure),
        )
        val atMs = SystemClock.elapsedRealtime()
        mutablePressure.value = pressure
        responseTracker.record(atMs, pressure)
        history.add(PressureSample(atMs, snapshot.input, pressure))
    }

    private companion object {
        const val SAMPLE_INTERVAL_MS = 10_000L
        const val HISTORY_CAPACITY = 360
        const val CONFIDENCE_WINDOW = 12
    }
}

internal object BackgroundWork {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private val pacing = Mutex()
    private var sampler: PressureSampler? = null

    suspend fun checkpoint(context: Context) {
        currentCoroutineContext().ensureActive()
        val delayMs = samplerFor(context).work.value?.backgroundDelayMs ?: 0L
        if (delayMs > 0) {
            pacing.withLock { delay(delayMs) }
        }
    }

    @Synchronized
    private fun samplerFor(context: Context): PressureSampler =
        sampler ?: PressureSampler(context).also {
            it.start(scope)
            sampler = it
        }
}

internal suspend fun PressureSampler.awaitMlWork(onPause: suspend (Boolean) -> Unit) {
    currentCoroutineContext().ensureActive()
    if (work.value?.pauseMl != true) return
    onPause(true)
    work.first { it?.pauseMl != true }
    onPause(false)
}
