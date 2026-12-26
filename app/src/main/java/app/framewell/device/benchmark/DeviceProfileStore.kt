package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import java.io.File
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import kotlinx.serialization.SerializationException

internal class DeviceProfileStore(private val file: File) {
    fun load(): DeviceProfile? {
        if (!file.isFile) return null
        return try {
            CoreJson.format.decodeFromString(DeviceProfile.serializer(), file.readText())
        } catch (error: SerializationException) {
            null
        }
    }

    fun recordProbes(profile: DeviceProfile): DeviceProfile {
        val timings = askCore("render", "probeTimings") {}.jsonObject.mapValues { it.value.jsonPrimitive.longOrNull }
        return profile.copy(rendererProbeUs = timings)
    }

    fun save(profile: DeviceProfile) {
        val temp = File(file.path + TEMP_SUFFIX)
        temp.writeText(CoreJson.format.encodeToString(DeviceProfile.serializer(), profile))
        Files.move(temp.toPath(), file.toPath(), StandardCopyOption.REPLACE_EXISTING)
    }

    private companion object {
        const val TEMP_SUFFIX = ".tmp"
    }
}
