package app.framewell.portable

import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Media
import java.io.File
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
internal data class Ceiling(val maxBytes: Long, val failure: ArchiveFailure)

@Serializable
internal data class Allowance(val ceilings: List<Ceiling>, val minFreeBytes: Long) {
    fun admit(entryBytes: Long) {
        val exceeded = ceilings.firstOrNull { entryBytes > it.maxBytes } ?: return
        throw ArchiveException(exceeded.failure)
    }
}

@Serializable
internal data class PlannedSource(
    val path: String,
    val kind: EntryKind,
    val source: String,
    val label: String,
    val sizeHint: Long,
)

internal object ArchiveRules {
    private val entryList = ListSerializer(ArchiveEntry.serializer())

    fun allowEntry(name: String, seen: Collection<String>, copiedBytes: Long): Allowance = allowance(
        ask("allowEntry") {
            put("name", name)
            put("seen", JsonArray(seen.map(::JsonPrimitive)))
            put("copiedBytes", copiedBytes)
        },
    )

    fun allowSource(count: Int, copiedBytes: Long): Allowance = allowance(
        ask("allowSource") {
            put("count", count)
            put("copiedBytes", copiedBytes)
        },
    )

    fun manifest(entries: List<ArchiveEntry>): String = ask("manifest") {
        put("entries", CoreJson.format.encodeToJsonElement(entryList, entries))
    }.jsonPrimitive.content

    fun verify(manifest: String?, extracted: Map<String, CopiedEntry>): List<ArchiveEntry> = entries(
        ask("verify") {
            put("manifest", manifest)
            put(
                "extracted",
                buildJsonObject {
                    extracted.forEach { (path, copied) ->
                        put(
                            path,
                            buildJsonObject {
                                put("sizeBytes", copied.sizeBytes)
                                put("sha256", copied.sha256)
                            },
                        )
                    }
                },
            )
        },
    )

    fun plan(directory: File): List<PlannedSource> = CoreJson.format.decodeFromJsonElement(
        ListSerializer(PlannedSource.serializer()),
        ask("plan") { put("directory", directory.absolutePath) },
    )

    fun rebase(directory: File, directoryUri: String, entries: List<ArchiveEntry>): List<Media> =
        CoreJson.format.decodeFromJsonElement(
            ListSerializer(Media.serializer()),
            ask("rebase") {
                put("directory", directory.absolutePath)
                put("directoryUri", directoryUri)
                put("entries", CoreJson.format.encodeToJsonElement(entryList, entries))
            },
        )

    private fun allowance(data: JsonElement): Allowance =
        CoreJson.format.decodeFromJsonElement(Allowance.serializer(), data)

    private fun entries(data: JsonElement): List<ArchiveEntry> =
        CoreJson.format.decodeFromJsonElement(entryList, data)

    private fun ask(op: String, fields: JsonObjectBuilder.() -> Unit): JsonElement {
        val request = buildJsonObject {
            put("type", "archive")
            put("op", op)
            fields()
        }
        return try {
            CoreJson.unwrap(NativeCore.call(request.toString()))
        } catch (error: CoreException) {
            val failure = ArchiveFailure.entries.firstOrNull { it.name == error.message } ?: throw error
            throw ArchiveException(failure, cause = error)
        }
    }
}
