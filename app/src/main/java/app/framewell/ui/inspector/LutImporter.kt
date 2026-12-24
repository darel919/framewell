package app.framewell.ui.inspector

import android.content.Context
import android.net.Uri
import app.framewell.R
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.media.source.readSourceInfo
import app.framewell.media.writeAtomically
import java.io.File
import java.io.IOException
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

object LutImporter {
    private const val LUT_DIRECTORY = "luts"

    suspend fun import(context: Context, projectDir: File, source: Uri): String = withContext(Dispatchers.IO) {
        val text = context.contentResolver.openInputStream(source)?.use { it.bufferedReader().readText() }
            ?: throw IOException(context.getString(R.string.lut_unreadable))
        validate(context, text)
        val name = File(readSourceInfo(context, source).name).name
        val target = File(File(File(projectDir, LUT_DIRECTORY), UUID.randomUUID().toString()), name)
        target.writeAtomically { temp -> temp.writeText(text) }
        target.absolutePath
    }

    private fun validate(context: Context, text: String) {
        val request = buildJsonObject {
            put("type", "parseCube")
            put("text", text)
        }.toString()
        try {
            CoreJson.unwrap(NativeCore.call(request))
        } catch (error: CoreException) {
            throw IOException(context.getString(R.string.lut_invalid), error)
        }
    }
}
