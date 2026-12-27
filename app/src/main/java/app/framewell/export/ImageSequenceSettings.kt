package app.framewell.export

import android.content.Context
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.provider.DocumentsContract
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.Rate
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

@Serializable
enum class ImageDepth {
    @SerialName("eight") Eight,
    @SerialName("sixteen") Sixteen,
}

@Serializable
internal data class ImageSequenceQuote(
    val signal: String,
    val frames: Long,
    val width: Int,
    val height: Int,
    val rate: Rate,
    val requiredBytes: Long,
)

internal fun imageSequenceQuote(project: Project, depth: ImageDepth, range: ExportRange?): ImageSequenceQuote =
    CoreJson.format.decodeFromJsonElement(
        ImageSequenceQuote.serializer(),
        askCore("export", "imageQuote") {
            putProject(project)
            putImageOptions(depth, range?.startUs ?: 0L, range?.endUs)
        },
    )

internal fun JsonObjectBuilder.putImageOptions(depth: ImageDepth, startUs: Long, endUs: Long?) {
    putJsonObject("options") {
        put("depth", CoreJson.format.encodeToJsonElement(ImageDepth.serializer(), depth))
        put("startUs", startUs)
        put("endUs", endUs)
    }
}

internal fun imageDestination(folder: Uri): String = CoreJson.string(
    askCore("export", "imageDestination") {
        val treeId = if (folder.authority == "com.android.externalstorage.documents" && DocumentsContract.isTreeUri(folder)) {
            DocumentsContract.getTreeDocumentId(folder)
        } else {
            ""
        }
        put("treeId", treeId)
    },
)

internal fun isImageTestBuild(context: Context): Boolean =
    (context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0

internal fun imageReleaseHeld(context: Context): Boolean = askCore("export", "imageReleaseHold") {
    put("testBuild", isImageTestBuild(context))
}.jsonPrimitive.boolean
