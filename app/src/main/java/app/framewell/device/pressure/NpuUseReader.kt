package app.framewell.device.pressure

import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.InferenceTiming
import app.framewell.ml.RouteSelection

internal object NpuUseReader {
    fun read(selection: RouteSelection?, timing: InferenceTiming?, nowMs: Long): Reading<Float> {
        if (selection == null) return Reading.Unavailable(NO_ROUTE_REPORTED)
        if ((selection as? RouteSelection.Selected)?.routeUsed != InferenceRoute.Npu) {
            return Reading.Unavailable(NO_NPU_ROUTE)
        }
        val busyPercent = timing?.busyPercent(nowMs) ?: return Reading.Unavailable(NO_INFERENCE_TIMING)
        return Reading.Available(busyPercent)
    }

    private const val NO_ROUTE_REPORTED = "no ML session has reported an NPU route"
    private const val NO_NPU_ROUTE = "no NPU route"
    private const val NO_INFERENCE_TIMING = "no NPU inference timing yet"
}
