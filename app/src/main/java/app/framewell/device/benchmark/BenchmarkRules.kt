package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

@Serializable
internal data class BenchmarkMeasurements(
    val codec: CodecCapability,
    val h264: H264Throughput?,
    val fillRateMpxPerSec: Float?,
    val storageMbPerSec: Float,
    val recordingLatencyUs: Long,
    val audioMixCostPerTrack: Float?,
)

@Serializable
internal class BenchmarkProfileRequest(val identity: BuildIdentity, val measurements: BenchmarkMeasurements)

internal object BenchmarkRules {
    fun profile(identity: BuildIdentity, measurements: BenchmarkMeasurements): DeviceProfile =
        deviceCall<BenchmarkProfileRequest, DeviceProfile>(
            "benchmarkProfile",
            BenchmarkProfileRequest(identity, measurements),
        )
}
