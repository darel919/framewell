package app.framewell.device.pressure

import app.framewell.device.EstimateConfidence
import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

internal object TimeToFailureConfidence {
    fun of(estimates: List<Float?>): EstimateConfidence =
        deviceCall<EstimatesRequest, EstimateConfidence>("timeToFailure", EstimatesRequest(estimates))
}

@Serializable
internal class EstimatesRequest(val estimates: List<Float?>)
