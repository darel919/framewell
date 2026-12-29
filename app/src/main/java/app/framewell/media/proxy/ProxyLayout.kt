package app.framewell.media.proxy

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.writeAtomically
import java.io.File
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.put

@Serializable
private data class ProxyNames(
    val root: String,
    val queueFile: String,
    val output: String,
    val manifest: String,
    val identity: String,
    val candidate: String,
)

internal class ProxyLayout(cacheDir: File) {
    private val names: ProxyNames = CoreJson.format.decodeFromJsonElement(
        ProxyNames.serializer(),
        askCore("media", "proxyNames") {},
    )
    private val root = File(cacheDir, names.root)
    val queueFile = File(root, names.queueFile)

    fun checkpointDir(mediaId: String): File = File(root, mediaId)

    fun segmentFile(mediaId: String, index: Int): File =
        File(checkpointDir(mediaId), segmentName(index))

    fun segmentRouteFile(mediaId: String, index: Int): File =
        File(checkpointDir(mediaId), "${segmentName(index)}.route")

    fun readSegmentRoute(mediaId: String, index: Int): String? = runCatching {
        segmentRouteFile(mediaId, index).takeIf { it.isFile }?.readText()
    }.getOrNull()

    fun writeSegmentRoute(mediaId: String, index: Int, route: String) {
        segmentRouteFile(mediaId, index).writeAtomically { it.writeText(route) }
    }

    fun outputFile(mediaId: String): File = File(checkpointDir(mediaId), names.output)

    fun manifestFile(mediaId: String): File = File(checkpointDir(mediaId), names.manifest)

    fun candidateFile(mediaId: String): File = File(checkpointDir(mediaId), names.candidate)

    fun commitFor(mediaId: String): ProxyCommit = ProxyCommit(outputFile(mediaId), manifestFile(mediaId))

    fun readIdentity(mediaId: String): String? =
        File(checkpointDir(mediaId), names.identity).takeIf { it.isFile }?.readText()

    fun writeIdentity(mediaId: String, identity: String) {
        File(checkpointDir(mediaId), names.identity).writeAtomically { it.writeText(identity) }
    }

    fun clear(mediaId: String) {
        val files = checkpointDir(mediaId).listFiles().orEmpty()
        val stale = staleNames(files.map { it.name }).toSet()
        files.filter { it.name in stale }.forEach { it.deleteRecursively() }
    }

    private fun segmentName(index: Int): String =
        CoreJson.string(askCore("media", "segmentName") { put("index", index) })

    private fun staleNames(candidates: List<String>): List<String> =
        askCore("media", "staleNames") {
            put("names", JsonArray(candidates.map { JsonPrimitive(it) }))
        }.jsonArray.map { CoreJson.string(it) }
}
