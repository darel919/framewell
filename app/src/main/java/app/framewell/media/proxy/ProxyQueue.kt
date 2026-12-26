package app.framewell.media.proxy

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.writeAtomically
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put
import java.io.File

internal class ProxyQueue(private val file: File) {
    suspend fun head(): ProxyJob? = locked {
        val element = askCore("media", "queueHead") { put("queue", read()) }
        if (element is JsonNull) null else CoreJson.format.decodeFromJsonElement(ProxyJob.serializer(), element)
    }

    suspend fun isEmpty(): Boolean = head() == null

    suspend fun add(job: ProxyJob) = update("queueAdd") { put("job", jobJson(job)) }

    suspend fun replace(job: ProxyJob) = update("queueReplace") { put("job", jobJson(job)) }

    suspend fun remove(mediaId: String) = update("queueRemove") { put("mediaId", mediaId) }

    private suspend fun update(op: String, fields: JsonObjectBuilder.() -> Unit) = locked {
        val updated = askCore("media", op) {
            put("queue", read())
            fields()
        }
        write(CoreJson.string(updated))
    }

    private suspend fun <T> locked(block: () -> T): T = lock.withLock {
        withContext(Dispatchers.IO) { block() }
    }

    private fun read(): String = if (file.isFile) file.readText() else ""

    private fun write(queue: String) {
        file.writeAtomically { temp -> temp.writeText(queue) }
    }

    private fun jobJson(job: ProxyJob): JsonElement = CoreJson.format.encodeToJsonElement(ProxyJob.serializer(), job)

    private companion object {
        val lock = Mutex()
    }
}
