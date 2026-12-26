package app.framewell.device

import android.content.Context
import android.net.Uri
import android.util.Log
import app.framewell.device.benchmark.RendererProbes
import app.framewell.device.benchmark.AudioLatencyProbe
import app.framewell.device.benchmark.AudioMixProbe
import app.framewell.device.benchmark.BenchmarkMeasurements
import app.framewell.device.benchmark.BenchmarkRules
import app.framewell.device.benchmark.BuildIdentity
import app.framewell.device.benchmark.CodecProbe
import app.framewell.device.benchmark.DeviceProfileStore
import app.framewell.device.benchmark.GlFillRate
import app.framewell.engine.askCore
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import app.framewell.device.benchmark.GraphicsProbe
import app.framewell.device.benchmark.H264Throughput
import app.framewell.device.benchmark.StorageReadProbe
import app.framewell.device.benchmark.readMbPerSec
import app.framewell.device.benchmark.unavailableAsNull
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

class DeviceBenchmark(context: Context) {
    private val appContext = context.applicationContext
    private val store = DeviceProfileStore(File(appContext.filesDir, PROFILE_FILE_NAME))
    private val gate = Mutex()

    fun profile(): DeviceProfile? = store.load()?.takeIf { BuildIdentity.of(appContext).matches(it) }

    suspend fun run(force: Boolean = false): DeviceProfile = withContext(Dispatchers.IO) {
        RendererProbes.await()
        gate.withLock {
            val identity = BuildIdentity.of(appContext)
            val cached = if (force) null else store.load()?.takeIf { identity.matches(it) }
            val profile = store.recordProbes(cached ?: measure(identity))
            if (profile != cached) store.save(profile)
            profile
        }
    }

    suspend fun sourceReadSpeed(uri: Uri): Float = withContext(Dispatchers.IO) {
        val stream = appContext.contentResolver.openInputStream(uri)
            ?: throw IOException("Source cannot be opened for reading")
        stream.readMbPerSec(SOURCE_SAMPLE_BYTES)
    }

    fun graphicsCapabilities(): GraphicsCapabilities = GraphicsProbe(appContext).probe()

    private fun measure(identity: BuildIdentity): DeviceProfile {
        val graphics = graphicsCapabilities()
        val profile = BenchmarkRules.profile(
            identity,
            BenchmarkMeasurements(
                codec = CodecProbe.probe(),
                h264 = unavailableAsNull { H264Throughput.measure() },
                fillRateMpxPerSec = if (askCore("render", "measureGl") {}.jsonPrimitive.boolean) {
                    unavailableAsNull { GlFillRate.measure() }
                } else null,
                storageMbPerSec = StorageReadProbe(appContext.cacheDir).measure(),
                recordingLatencyUs = AudioLatencyProbe(appContext).measure(),
                audioMixCostPerTrack = unavailableAsNull { AudioMixProbe().costPerTrack() },
            ),
        )
        graphics.lines().forEach { Log.i(TAG, it) }
        Log.i(TAG, "Benchmark result: $profile")
        return profile
    }

    private companion object {
        const val TAG = "DeviceBenchmark"
        const val PROFILE_FILE_NAME = "device-profile.json"
        const val SOURCE_SAMPLE_BYTES = 64L * 1024 * 1024
    }
}
