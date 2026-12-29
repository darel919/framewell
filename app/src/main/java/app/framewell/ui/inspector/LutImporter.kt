package app.framewell.ui.inspector

import android.content.Context
import android.net.Uri
import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.source.readSourceInfo
import app.framewell.media.writeAtomically
import app.framewell.model.LutColourSpace
import app.framewell.model.LutKind
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.put

internal object LutImporter {
    private const val LUT_DIRECTORY = "luts"
    private const val MAX_LUT_BYTES = 16 * 1024 * 1024

    class Imported(val path: String, val record: LutRecord)

    suspend fun import(
        context: Context,
        projectDir: File,
        source: Uri,
        space: LutColourSpace,
        stage: LutKind,
    ): Imported = withContext(Dispatchers.IO) {
        val text = readLimited(context, source)
        val record = inspect(context, text, space, stage)
        val name = File(readSourceInfo(context, source).name).name
        val directory = File(File(projectDir, LUT_DIRECTORY), UUID.randomUUID().toString())
        val target = File(directory, name)
        target.writeAtomically { temp -> temp.writeText(text) }
        LutRecord.write(directory, record)
        Imported(target.absolutePath, record)
    }

    suspend fun respace(context: Context, lutPath: String, space: LutColourSpace, stage: LutKind): LutRecord =
        withContext(Dispatchers.IO) {
            val file = File(lutPath)
            val folder = file.parentFile ?: throw IOException(context.getString(R.string.lut_unreadable))
            if (file.length() > MAX_LUT_BYTES) throw IOException(context.getString(R.string.lut_invalid))
            val record = inspect(context, file.readText(), space, stage)
            LutRecord.write(folder, record)
            record
        }

    private fun readLimited(context: Context, source: Uri): String {
        val bytes = context.contentResolver.openInputStream(source)?.use { it.readAtMost(MAX_LUT_BYTES + 1) }
            ?: throw IOException(context.getString(R.string.lut_unreadable))
        if (bytes.size > MAX_LUT_BYTES) throw IOException(context.getString(R.string.lut_invalid))
        return bytes.decodeToString()
    }

    private fun InputStream.readAtMost(limit: Int): ByteArray {
        val collected = ByteArrayOutputStream()
        val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
        while (collected.size() < limit) {
            val read = read(buffer, 0, minOf(buffer.size, limit - collected.size()))
            if (read < 0) break
            collected.write(buffer, 0, read)
        }
        return collected.toByteArray()
    }

    private fun inspect(context: Context, text: String, space: LutColourSpace, stage: LutKind): LutRecord {
        val reply = try {
            askCore("color", "inspectLut") {
                put("text", text)
                put("space", CoreJson.format.encodeToJsonElement(LutColourSpace.serializer(), space))
                put("stage", CoreJson.format.encodeToJsonElement(LutKind.serializer(), stage))
            }
        } catch (error: CoreException) {
            throw IOException(context.getString(rejectionText(error.message)), error)
        }
        return CoreJson.format.decodeFromJsonElement(LutRecord.serializer(), reply)
    }

    @StringRes
    private fun rejectionText(code: String?): Int = when (code) {
        "lut.malformed" -> R.string.lut_rejected_malformed
        "lut.size" -> R.string.lut_rejected_size
        "lut.unsupportedFormat" -> R.string.lut_rejected_format
        "lut.domain" -> R.string.lut_rejected_domain
        "lut.nonFinite" -> R.string.lut_rejected_non_finite
        "lut.tooLarge" -> R.string.lut_rejected_too_large
        else -> R.string.lut_invalid
    }
}
