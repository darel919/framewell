package app.framewell.media.proxy

import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerializationException
import kotlinx.serialization.builtins.ListSerializer
import java.io.File

internal class ProxyQueue(private val file: File) {
    suspend fun head(): ProxyJob? = locked { read().firstOrNull() }

    suspend fun isEmpty(): Boolean = locked { read().isEmpty() }

    suspend fun add(job: ProxyJob) = locked { write(read().filterNot { it.mediaId == job.mediaId } + job) }

    suspend fun replace(job: ProxyJob) = locked { write(read().map { if (it.mediaId == job.mediaId) job else it }) }

    suspend fun remove(mediaId: String) = locked { write(read().filterNot { it.mediaId == mediaId }) }

    private suspend fun <T> locked(block: () -> T): T = lock.withLock {
        withContext(Dispatchers.IO) { block() }
    }

    private fun read(): List<ProxyJob> {
        if (!file.isFile) return emptyList()
        return try {
            CoreJson.format.decodeFromString(serializer, file.readText())
        } catch (error: SerializationException) {
            emptyList()
        }
    }

    private fun write(jobs: List<ProxyJob>) {
        file.writeAtomically { temp -> temp.writeText(CoreJson.format.encodeToString(serializer, jobs)) }
    }

    private companion object {
        val lock = Mutex()
        val serializer = ListSerializer(ProxyJob.serializer())
    }
}
