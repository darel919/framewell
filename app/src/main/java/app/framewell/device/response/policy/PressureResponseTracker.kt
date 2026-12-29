package app.framewell.device.response.policy

import app.framewell.device.Pressure
import app.framewell.device.pressure.PressureHistory
import app.framewell.device.response.history.PressureHistoryExport
import app.framewell.device.response.history.PressureHistoryRecord
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal class PressureResponseTracker(historyCapacity: Int) {
    private val policy = PressureResponsePolicy()
    private val records = PressureHistory<PressureHistoryRecord>(historyCapacity)
    private val mutableActive = MutableStateFlow<Set<PressureResponse>>(emptySet())

    private val mutableWork = MutableStateFlow<WorkSchedule?>(null)

    val work: StateFlow<WorkSchedule?> = mutableWork.asStateFlow()
    val active: StateFlow<Set<PressureResponse>> = mutableActive.asStateFlow()

    @Synchronized
    fun record(atMs: Long, pressure: Pressure) {
        val responses = policy.onSample(pressure.level)
        mutableWork.value = policy.work
        mutableActive.value = responses
        records.add(PressureHistoryRecord(atMs, pressure.level, pressure.score, responses))
    }

    fun history(): List<PressureHistoryRecord> = records.snapshot()

    fun exportHistory(): String = PressureHistoryExport.export(history())
}
