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

    suspend fun removeIfCurrent(job: ProxyJob): Boolean = locked {
        val queue = read()
        if (!isCurrent(queue, job)) return@locked false
        val updated = askCore("media", "queueRemove") {
            put("queue", queue)
            put("mediaId", job.mediaId)
        }
        write(CoreJson.string(updated))
        true
    }

    suspend fun replaceIfCurrent(job: ProxyJob, replacement: ProxyJob): Boolean = locked {
        val queue = read()
        if (!isCurrent(queue, job)) return@locked false
        val updated = askCore("media", "queueReplace") {
            put("queue", queue)
            put("job", jobJson(replacement))
        }
        write(CoreJson.string(updated))
        true
    }

    suspend fun publishIfCurrent(job: ProxyJob, publish: () -> Unit): Boolean = locked {
        val queue = read()
        if (!isCurrent(queue, job)) return@locked false
        publish()
        val updated = askCore("media", "queueRemove") {
            put("queue", queue)
            put("mediaId", job.mediaId)
        }
        write(CoreJson.string(updated))
        true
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

    private fun isCurrent(queue: String, job: ProxyJob): Boolean {
        val current = askCore("media", "queueFind") {
            put("queue", queue)
            put("mediaId", job.mediaId)
        }
        return current !is JsonNull && sameSource(current, job)
    }

    private fun sameSource(element: JsonElement, job: ProxyJob): Boolean {
        val queued = CoreJson.format.decodeFromJsonElement(ProxyJob.serializer(), element)
        return queued.sourceUri == job.sourceUri &&
            queued.durationUs == job.durationUs &&
            queued.sourceHeight == job.sourceHeight &&
            queued.sourceColour == job.sourceColour &&
            queued.selectedVideoTrackIndex == job.selectedVideoTrackIndex &&
            queued.firstVideoTrackIndex == job.firstVideoTrackIndex &&
            queued.frameRate == job.frameRate &&
            queued.sourceFingerprint == job.sourceFingerprint
    }

    private companion object {
        val lock = Mutex()
    }
}
