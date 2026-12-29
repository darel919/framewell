package app.framewell.device.response.policy

import app.framewell.device.PressureLevel
import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

internal class PressureResponsePolicy {
    private var state = ResponseState(active = emptyList(), calmRuns = emptyMap())

    val work: WorkSchedule? get() = state.work

    fun onSample(level: PressureLevel): Set<PressureResponse> {
        state = deviceCall<ResponseStepRequest, ResponseState>("responseStep", ResponseStepRequest(state, level))
        return state.active.toSet()
    }
}

@Serializable
internal class ResponseState(
    val active: List<PressureResponse>,
    val calmRuns: Map<PressureResponse, Int>,
    val work: WorkSchedule? = null,
)

@Serializable
internal data class WorkSchedule(val backgroundDelayMs: Long, val pauseMl: Boolean)

@Serializable
internal class ResponseStepRequest(val state: ResponseState, val level: PressureLevel)
