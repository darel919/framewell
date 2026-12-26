package app.framewell.ui.inspector

import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import java.io.File
import java.io.IOException
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable

@Serializable
internal data class LutRecord(
    val digest: String,
    val size: Int,
    val atlasSize: Int,
    val approximated: Boolean,
    val domainMin: List<Float>,
    val domainMax: List<Float>,
    val interpretation: String,
    val interpolation: String,
    val atlasPrecision: String? = null,
) {
    val declaredDomain: Boolean get() = interpretation == DECLARED

    companion object {
        private const val FILE_NAME = "lut.json"
        private const val DECLARED = "declared"

        fun readFor(lutPath: String): LutRecord? {
            val file = File(File(lutPath).parentFile, FILE_NAME)
            if (!file.isFile) return null
            return try {
                CoreJson.format.decodeFromString(LutRecord.serializer(), file.readText())
            } catch (error: SerializationException) {
                null
            } catch (error: IOException) {
                null
            }
        }

        fun write(directory: File, record: LutRecord) {
            File(directory, FILE_NAME).writeAtomically { temp ->
                temp.writeText(CoreJson.format.encodeToString(LutRecord.serializer(), record))
            }
        }
    }
}
